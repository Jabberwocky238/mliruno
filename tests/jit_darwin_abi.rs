//! Apple arm64 调用约定（`LlvmToAarch64::darwin`）：llvm 方言经选指令、寄存器分配写成 ELF，装进 JIT，在本机（macOS arm64）
//! 与 Rust 编译的宿主函数互相调用：栈上实参按大小紧挨着放、`zeroext` 由调用方 / 被调方零扩展、变参（`snprintf`）全上栈
#![cfg(feature = "dialect-aarch64")]
#![cfg(all(target_arch = "aarch64", target_os = "macos"))]

use std::num::NonZeroUsize;

use mliruno::context::{Context, StaticSingleAssignment};
use mliruno::format::dialects::builtin::ModuleOp;
use mliruno::format::Dialects;
use mliruno::format::dialects::aarch64::Aarch64 as Isa;
use mliruno::format::dialects::builtin::BuiltinDialect;
use mliruno::format::dialects::func::FuncDialect;
use mliruno::format::dialects::llvm::LlvmDialect;
use functable::MultiThreadExecutor;
use mliruno::pass::{Aarch64RegAlloc, Behaviors, LlvmToAarch64, PassCx, PassManager};
use mliruno::target::{Aarch64, ElfObject, ElfWriter, JitEngine, Module, ObjectBuilder};

/// 只用调用线程的执行器
fn one_thread() -> MultiThreadExecutor {
    MultiThreadExecutor::from(NonZeroUsize::MIN)
}

/// 9 个以上整数实参：后 4 个在栈上（Apple：偏移 0、2、4、8）
const IR: &str = r#"module {
  llvm.func @host_many(i32, i32, i32, i32, i32, i32, i32, i32, i8 {llvm.zeroext}, i16 {llvm.signext}, i32, i64) -> i64
  llvm.func @snprintf(!llvm.ptr, i64, !llvm.ptr, ...) -> i32
  llvm.func @call_many(%a: i32) -> i64 {
    %b = llvm.mlir.constant(200 : i8) : i8
    %c = llvm.mlir.constant(-5 : i16) : i16
    %d = llvm.mlir.constant(7 : i32) : i32
    %e = llvm.mlir.constant(1000000000000 : i64) : i64
    %r = llvm.call @host_many(%a, %a, %a, %a, %a, %a, %a, %a, %b, %c, %d, %e) : (i32, i32, i32, i32, i32, i32, i32, i32, i8 {llvm.zeroext}, i16 {llvm.signext}, i32, i64) -> i64
    llvm.return %r : i64
  }
  llvm.func @many(%a0: i32, %a1: i32, %a2: i32, %a3: i32, %a4: i32, %a5: i32, %a6: i32, %a7: i32, %b: i8 {llvm.zeroext}, %c: i16 {llvm.signext}, %d: i32, %e: i64) -> i64 {
    %k = llvm.mlir.constant(31 : i64) : i64
    %x0 = llvm.sext %a0 : i32 to i64
    %x7 = llvm.sext %a7 : i32 to i64
    %bx = llvm.zext %b : i8 to i64
    %cx = llvm.sext %c : i16 to i64
    %dx = llvm.sext %d : i32 to i64
    %s0 = llvm.add %x0, %x7 : i64
    %s1 = llvm.mul %s0, %k : i64
    %s2 = llvm.add %s1, %bx : i64
    %s3 = llvm.mul %s2, %k : i64
    %s4 = llvm.add %s3, %cx : i64
    %s5 = llvm.mul %s4, %k : i64
    %s6 = llvm.add %s5, %dx : i64
    %s7 = llvm.mul %s6, %k : i64
    %s8 = llvm.add %s7, %e : i64
    llvm.return %s8 : i64
  }
  llvm.func @ret_u8(%x: i32) -> (i8 {llvm.zeroext}) {
    %t = llvm.trunc %x : i32 to i8
    llvm.return %t : i8
  }
  llvm.func @fmt(%buf: !llvm.ptr, %f: !llvm.ptr) -> i32 {
    %n = llvm.mlir.constant(64 : i64) : i64
    %1 = llvm.mlir.constant(1 : i32) : i32
    %2 = llvm.mlir.constant(-2 : i32) : i32
    %3 = llvm.mlir.constant(3 : i64) : i64
    %4 = llvm.mlir.constant(2.5 : f64) : f64
    %r = llvm.call @snprintf(%buf, %n, %f, %1, %2, %3, %4) vararg(!llvm.func<i32 (ptr, i64, ptr, ...)>) : (!llvm.ptr, i64, !llvm.ptr, i32, i32, i64, f64) -> i32
    llvm.return %r : i32
  }
}
"#;

/// `host_many` 与 IR 里 `many` 算的同一个值
fn mix(a0: i32, a7: i32, b: u8, c: i16, d: i32, e: i64) -> i64 {
    let k = 31i64;
    ((((i64::from(a0) + i64::from(a7)) * k + i64::from(b)) * k + i64::from(c)) * k + i64::from(d)) * k + e
}

#[allow(clippy::too_many_arguments)]
extern "C" fn host_many(a0: i32, _a1: i32, _a2: i32, _a3: i32, _a4: i32, _a5: i32, _a6: i32, a7: i32, b: u8, c: i16, d: i32, e: i64) -> i64 {
    mix(a0, a7, b, c, d, e)
}

unsafe extern "C" {
    fn snprintf(buf: *mut u8, n: usize, fmt: *const u8, ...) -> i32;
}

#[test]
// 把生成的机器码映射成可执行内存再跳进去跑：Miri 是解释器，做不了
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn darwin_calls() {
    let mut ds = Dialects::new();
    ds.add(Isa::default());
    ds.add(FuncDialect::all());
    ds.add(BuiltinDialect::all());
    ds.add(LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = one_thread();
    let mut cfg = ds.parse((&exec, &ctx), IR).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(LlvmToAarch64::darwin()).add(Aarch64RegAlloc::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    let top = ssa.cfg().top();
    let module = ssa.block(top).ops().find(|&o| ssa.op(o).is::<ModuleOp>()).unwrap();
    let body = ssa.region(ssa.op(module).regions()[0]).blocks()[0];
    let b = ObjectBuilder::new();
    let obj = ElfObject::new(ElfWriter::new(Aarch64::new()), &b, Module::new(&ds, &ctx, &ssa, body));
    let mut jit = JitEngine::new(Aarch64::new()).unwrap();
    let resolve = |n: &str| match n {
        "host_many" => Some(host_many as *const () as u64),
        "snprintf" => Some(snprintf as *const () as u64),
        _ => None,
    };
    jit.add(&exec, &obj, &resolve).unwrap();
    let addr = |n: &str| jit.function(n).unwrap().addr() as usize;

    // JIT 调宿主：栈上 i8 / i16 / i32 / i64 紧挨着放，i8 零扩展
    // SAFETY: 装进去的 call_many 就是这个签名
    let call_many = unsafe { core::mem::transmute::<usize, extern "C" fn(i32) -> i64>(addr("call_many")) };
    assert_eq!(call_many(3), mix(3, 3, 200, -5, 7, 1_000_000_000_000));

    // 宿主调 JIT：被调方从紧挨着放的栈上读
    type Many = extern "C" fn(i32, i32, i32, i32, i32, i32, i32, i32, u8, i16, i32, i64) -> i64;
    // SAFETY: 同上
    let many = unsafe { core::mem::transmute::<usize, Many>(addr("many")) };
    assert_eq!(many(-4, 0, 0, 0, 0, 0, 0, 9, 250, -300, -7, 42), mix(-4, 9, 250, -300, -7, 42));

    // 返回值零扩展：按 u32 看高位也得是 0
    // SAFETY: 返回 i8 {zeroext} 的函数按 u32 读结果（Apple 约定被调方零扩展到 32 位）
    let ret_u8 = unsafe { core::mem::transmute::<usize, extern "C" fn(i32) -> u32>(addr("ret_u8")) };
    assert_eq!(ret_u8(200), 200);

    // 变参全上栈：snprintf 读得对
    // SAFETY: 同上
    let fmt = unsafe { core::mem::transmute::<usize, extern "C" fn(*mut u8, *const u8) -> i32>(addr("fmt")) };
    let mut buf = [0u8; 64];
    let n = fmt(buf.as_mut_ptr(), c"%d %d %lld %.1f".as_ptr().cast());
    assert_eq!(&buf[..n as usize], b"1 -2 3 2.5");
}
