//! 截断出来的窄整数高位不定义：装进 JIT 真的执行，高位不为 0、低位为 0 的输入也要走对。
#![cfg(any(all(feature = "dialect-aarch64", target_arch = "aarch64"), all(feature = "dialect-x86", target_arch = "x86_64")))]
#![cfg(any(target_os = "macos", target_os = "linux"))]

use std::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use mliruno::context::{Context, StaticSingleAssignment};
use mliruno::format::dialects::builtin::ModuleOp;
use mliruno::format::Dialects;
use mliruno::format::dialects::builtin::BuiltinDialect;
use mliruno::format::dialects::llvm::LlvmDialect;
use mliruno::pass::{Behaviors, PassCx, PassManager};
use mliruno::target::{ElfObject, ElfWriter, JitEngine, Module, ObjectBuilder};

#[cfg(target_arch = "aarch64")]
use mliruno::{format::dialects::aarch64::Aarch64 as Isa, pass::{Aarch64RegAlloc as RegAlloc, LlvmToAarch64 as Select}, target::Aarch64 as Machine};
#[cfg(target_arch = "x86_64")]
use mliruno::{format::dialects::x86::{Bits64, X86}, pass::{LlvmToX86 as Select, X86RegAlloc as RegAlloc}, target::X86_64 as Machine};

/// 只用调用线程的执行器
fn one_thread() -> MultiThreadExecutor {
    MultiThreadExecutor::from(NonZeroUsize::MIN)
}

#[cfg(target_arch = "x86_64")]
type Isa = X86<Bits64>;

/// `x` 截成 `i{w}` 后与 0 按 `predicate` 比，成立返回 1
fn branch(w: u32, predicate: u32) -> String {
    let (cast, v) = if w == 64 { (String::new(), "%x") } else { (format!("    %t = llvm.trunc %x : i64 to i{w}\n"), "%t") };
    format!(
        "  llvm.func @f{w}_{predicate}(%x: i64) -> i64 {{
{cast}    %k = llvm.mlir.constant(0 : i{w}) : i{w}
    %c = \"llvm.icmp\"({v}, %k) <{{predicate = {predicate} : i64}}> : (i{w}, i{w}) -> i1
    llvm.cond_br %c, ^bb1, ^bb2
  ^bb1:
    %1 = llvm.mlir.constant(1 : i64) : i64
    llvm.return %1 : i64
  ^bb2:
    %0 = llvm.mlir.constant(0 : i64) : i64
    llvm.return %0 : i64
  }}
"
    )
}

const EQ: u32 = 0;
const NE: u32 = 1;
const WIDTHS: [u32; 4] = [8, 16, 32, 64];

#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn a_zero_test_reads_only_the_bits_of_its_type() {
    let functions: String = WIDTHS.iter().flat_map(|&w| [branch(w, EQ), branch(w, NE)]).collect();
    let ir = format!("module {{\n{functions}}}\n");
    let mut ds = Dialects::new();
    ds.add(Isa::default());
    ds.add(BuiltinDialect::all());
    ds.add(LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = one_thread();
    let mut cfg = ds.parse((&exec, &ctx), &ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(Select::new()).add(RegAlloc::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    let top = ssa.cfg().top();
    let module = ssa.block(top).ops().find(|&o| ssa.op(o).is::<ModuleOp>()).unwrap();
    let body = ssa.region(ssa.op(module).regions()[0]).blocks()[0];
    let b = ObjectBuilder::new();
    let obj = ElfObject::new(ElfWriter::new(Machine::default()), &b, Module::new(&ds, &ctx, &ssa, body));
    let mut jit = JitEngine::new(Machine::default()).unwrap();
    jit.add(&exec, &obj, &|_| None).unwrap();
    for w in WIDTHS {
        for predicate in [EQ, NE] {
            let addr = jit.function(&format!("f{w}_{predicate}")).unwrap().addr() as usize;
            // SAFETY: 装进去的函数都是这个签名
            let f = unsafe { core::mem::transmute::<usize, extern "C" fn(u64) -> u64>(addr) };
            for x in [0, 1, 1 << 7, 1 << 8, 1 << 16, 1 << 31, 1 << 32, 0xffff_fffb_0000_0000, 1 << 63, u64::MAX] {
                let zero = x << (64 - w) == 0;
                assert_eq!(f(x), u64::from(zero == (predicate == EQ)), "i{w}，谓词 {predicate}，{x:#x}");
            }
        }
    }
}
