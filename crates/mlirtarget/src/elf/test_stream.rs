//! 流式写出（[`ElfWriter::write_module`]）：多线程执行器下按函数并行编码、编好一个写一个，
//! 结果必须与"先在内存里建好 [`Object`] 再写"逐字节相同。

use std::num::NonZeroUsize;

use mlircontext::{At, Context, ControlFlowGraph, Operation, StaticSingleAssignment};
use mlirformat::dialects::memref::{GlobalOp, MemrefDialect};
use mlirformat::{Dialect, Dialects};
use functable::MultiThreadExecutor;

use super::{Aarch64, ElfArch, ElfReloc, ElfWriter};
use crate::{AsmText, ElfObject, Memory, Module, ObjectBuilder, Reloc, Target, TargetError};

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

/// `n` 个函数（长短不一，第 5 个特别大，互相调用、取数据地址）加两个全局数据
fn module(ds: &Dialects, ctx: &Context, n: usize) -> ControlFlowGraph {
    use mlirformat::dialects::func::FuncOp;
    let mut cfg = ds.parse((&crate::test_exec(), ctx), "memref.global constant @msg : memref<3xi8> = dense<[104, 105, 0]>\nmemref.global @code : memref<1xi32> = dense<42>\n").unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.cfg().top();
    for i in 0..n {
        let f = FuncOp { sym_name: format!("f{i}"), sym_visibility: (i % 3 == 0).then(|| "private".into()), ..FuncOp::default() };
        let op = ds.create_op(&mut ssa, &f, At::End(top));
        let r = ssa.op(op).regions()[0];
        let mut src = String::new();
        for k in 0..if i == 5 { 4000 } else { (i * 7) % 23 } {
            src += &format!("add x{}, x{}, #{}\n", k % 8, (k + 1) % 8, k % 4096);
        }
        src += &format!("adrp x0, msg\nadd x0, x0, :lo12:msg\nbl f{}\nret\n", (i + 1) % n);
        ds.parse_asm("aarch64", ctx, &mut ssa, r, &src).unwrap();
    }
    cfg
}

/// aarch64 但用 REL（addend 写进节内容）：检验流式写出时回头改 `.text`
struct Aarch64Rel;

impl ElfArch for Aarch64Rel {
    fn machine(&self) -> u16 {
        Aarch64::new().machine()
    }
    fn class64(&self) -> bool {
        true
    }
    fn rela(&self) -> bool {
        false
    }
    fn function_align(&self) -> u64 {
        4
    }
    fn relocs(&self, r: &Reloc) -> Result<Vec<ElfReloc>, TargetError> {
        // 让 addend 非零，改写才看得出来
        Ok(Aarch64::new().relocs(r)?.into_iter().map(|e| ElfReloc { addend: 0x1234_5678, ..e }).collect())
    }
}

fn both<A: ElfArch>(arch: impl Fn() -> ElfWriter<A>, n: usize) -> (Vec<u8>, Vec<u8>) {
    let ds = dialects();
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = module(&ds, &ctx, n);
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let w = arch();
    let b = ObjectBuilder::new();
    let obj = b.build(&crate::one_thread(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }, &w.arch().layout()).unwrap();
    let mut whole = Memory::new();
    w.write(&obj, &mut whole).unwrap();
    let pool = MultiThreadExecutor::from(NonZeroUsize::new(4).unwrap());
    let mut streamed = Memory::new();
    ElfObject::new(arch(), &b, Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }).emit(&pool, &mut streamed).unwrap();
    (whole.into_bytes(), streamed.into_bytes())
}

#[test]
fn streamed_equals_whole() {
    let (whole, streamed) = both(|| ElfWriter::new(Aarch64::new()), 300);
    assert_eq!(whole.len(), streamed.len());
    assert!(whole == streamed, "流式写出与整体写出不同");
}

#[test]
fn streamed_rel_patches_text() {
    let (whole, streamed) = both(|| ElfWriter::new(Aarch64Rel), 16);
    assert!(whole == streamed, "REL 流式写出与整体写出不同");
    // addend 确实写进了 .text（bl 的低 4 字节被改成 0x12345678）
    assert!(streamed.windows(4).any(|w| w == 0x1234_5678u32.to_le_bytes()));
}

#[test]
fn streamed_parallel_build_matches() {
    // build 本身用多线程执行器，结果与单线程相同
    let ds = dialects();
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = module(&ds, &ctx, 40);
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let layout = Aarch64::new().layout();
    let b = ObjectBuilder::new();
    let one = b.build(&crate::one_thread(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }, &layout).unwrap();
    let many = b.build(&MultiThreadExecutor::from(NonZeroUsize::new(4).unwrap()), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }, &layout).unwrap();
    let w = ElfWriter::new(Aarch64::new());
    let (mut x, mut y) = (Memory::new(), Memory::new());
    w.write(&one, &mut x).unwrap();
    w.write(&many, &mut y).unwrap();
    assert!(x.into_bytes() == y.into_bytes());
}

/// 汇编分批并行打印：几批、一批里有特别大的函数，写出的次序与内容都同单线程
#[test]
fn asm_text_parallel_matches() {
    let ds = dialects();
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = module(&ds, &ctx, 300);
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let text = |exec: &MultiThreadExecutor| {
        let mut out = Memory::new();
        AsmText::new(Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }).emit(exec, &mut out).unwrap();
        String::from_utf8(out.into_bytes()).unwrap()
    };
    let one = text(&crate::one_thread());
    assert_eq!(one.lines().filter(|l| l.starts_with('f') && l.ends_with(':')).collect::<Vec<_>>(), (0..300).map(|i| format!("f{i}:")).collect::<Vec<_>>());
    assert!(one == text(&MultiThreadExecutor::from(NonZeroUsize::new(4).unwrap())));
}

#[test]
fn streamed_error_is_reported() {
    // 模块里有不认识的 op：报错
    let ds = dialects();
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = module(&ds, &ctx, 2);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.cfg().top();
    let op = ssa.create(Operation::new(ctx.sym("func.return")));
    ssa.op_mut(op).insert(At::End(top));
    let pool = MultiThreadExecutor::from(NonZeroUsize::new(2).unwrap());
    let b = ObjectBuilder::new();
    let r = ElfObject::new(ElfWriter::new(Aarch64::new()), &b, Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: top }).emit(&pool, &mut Memory::new());
    assert!(r.is_err());
}
