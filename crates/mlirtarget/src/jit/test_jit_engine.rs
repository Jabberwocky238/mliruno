//! JIT 阶段 0：aarch64 模块（函数互相调用、读写全局数据、调宿主函数）经 `ElfObject` 写进内存、装入后在本机执行

use alloc::string::String;

use mlircontext::{At, Context, StaticSingleAssignment};
use mlirformat::dialects::memref::{GlobalOp, MemrefDialect};
use mlirformat::{Dialect, Dialects};

use super::JitEngine;
use crate::{Aarch64, ElfObject, ElfWriter, Module, ObjectBuilder};

fn dialects() -> Dialects {
    use mlirformat::dialects::aarch64::Aarch64 as Isa;
    use mlirformat::dialects::func::{FuncDialect, FuncOp};
    let mut ds = Dialects::new();
    ds.add(Isa::default());
    let mut f = FuncDialect::default();
    f.register_op::<FuncOp>();
    ds.add(f);
    let mut m = MemrefDialect::default();
    m.register_op::<GlobalOp>();
    ds.add(m);
    ds
}

/// 加一个函数 `name`（`private` 为局部），函数体是汇编 `asm`
fn func(ds: &Dialects, ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, name: &str, private: bool, asm: &str) {
    use mlirformat::dialects::func::FuncOp;
    let f = FuncOp { sym_name: String::from(name), sym_visibility: private.then(|| "private".into()), ..FuncOp::default() };
    let top = ssa.cfg().top();
    let op = ds.create_op(ssa, &f, At::End(top));
    let r = ssa.op(op).regions()[0];
    ds.parse_asm("aarch64", ctx, ssa, r, asm).unwrap();
}

extern "C" fn host_triple(x: i64) -> i64 {
    3 * x
}

/// 按 `extern "C" fn(i64) -> i64` 调用地址 `addr`
fn call(addr: u64, x: i64) -> i64 {
    // SAFETY: 测试装进去的都是这个签名的函数
    let f = unsafe { core::mem::transmute::<usize, extern "C" fn(i64) -> i64>(addr as usize) };
    f(x)
}

#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn elf_module_runs() {
    let ds = dialects();
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ds.parse((&crate::one_thread(), &ctx), "memref.global @counter : memref<1xi64> = dense<5>\nmemref.global \"private\" constant @k : memref<1xi64> = dense<100>\n").unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    // inc(x) = x + 1（局部函数）
    func(&ds, &ctx, &mut ssa, "inc", true, "add x0, x0, #1\nret\n");
    // f(x) = triple(inc(x)) + k + counter；counter += 1
    func(
        &ds,
        &ctx,
        &mut ssa,
        "f",
        false,
        "stp x29, x30, [sp, #-16]!\nbl inc\nbl host_triple\nadrp x1, k\nadd x1, x1, :lo12:k\nldr x1, [x1]\nadd x0, x0, x1\nadrp x2, counter\nadd x2, x2, :lo12:counter\nldr x3, [x2]\nadd x0, x0, x3\nadd x3, x3, #1\nstr x3, [x2]\nldp x29, x30, [sp], #16\nret\n",
    );
    let b = ObjectBuilder::new();
    let obj = ElfObject::new(ElfWriter::new(Aarch64::new()), &b, Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() });
    let mut jit = JitEngine::new(Aarch64::new()).unwrap();
    let resolve = |n: &str| (n == "host_triple").then_some(host_triple as extern "C" fn(i64) -> i64 as usize as u64);
    jit.add(&crate::one_thread(), &obj, &resolve).unwrap();
    let f = jit.function("f").unwrap().addr();
    assert_eq!(call(f, 1), 3 * 2 + 100 + 5);
    assert_eq!(call(f, 1), 3 * 2 + 100 + 6);
    assert!(jit.function("inc").is_none(), "局部函数不进符号表");
    let counter = jit.object("counter").unwrap();
    // SAFETY: counter 是装进数据区的 8 字节对象
    assert_eq!(unsafe { *(counter as *const i64) }, 7);
}
