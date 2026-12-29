//! 单元测试共用：一条指令的 汇编 ⇄ 机器码 ⇄ op 结构体 往返核对。

use core::fmt::Debug;

use mlircontext::{At, Context, ControlFlowGraph, Op, StaticSingleAssignment};

use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, PrintError};

/// 单条编码
pub(super) fn mc<T: MCPrint>(t: &T, ctx: &Context, ssa: &StaticSingleAssignment<'_>) -> Result<alloc::vec::Vec<u8>, PrintError> {
    let mut out = McOut::new();
    t.mc_print(ctx, ssa, &mut out)?;
    Ok(out.into_parts().0)
}

/// 每项 `(首选汇编, 机器码字)`：
/// 汇编读入 → 编码等于该字；该字读入 → 打印等于该汇编、再编码不变；建成 op 后 `TryFrom` 取回的结构体不变。
pub(super) fn check_asm_mc<T>(cases: &[(&str, u32)])
where
    T: Op + for<'a> AsmParse<'a> + AsmPrint + for<'a> MCParse<'a> + MCPrint + PartialEq + Debug,
{
    let ctx = Context::new();
    for &(asm, word) in cases {
        let bytes = word.to_le_bytes();

        let mut cfg = ControlFlowGraph::new(&ctx);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let top = ssa.cfg().top();
        let mut p = AsmCursor::new(asm, top);
        let t = T::asm_parse(&ctx, &mut ssa, &mut p).unwrap_or_else(|e| panic!("读 `{asm}`：{e}"));
        assert_eq!(mc(&t, &ctx, &ssa).unwrap(), bytes, "`{asm}` 的编码");
        let op = ssa.create(t.to_op(ssa.cfg().interners()));
        ssa.op_mut(op).insert(At::End(top));
        assert_eq!(ssa.op(op).get::<T>().as_ref(), Some(&t), "`{asm}` 建成 op 后取回");

        let mut cfg = ControlFlowGraph::new(&ctx);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let top = ssa.cfg().top();
        let mut p = McCursor::new(&bytes, top);
        let t = T::mc_parse(&ctx, &mut ssa, &mut p).unwrap_or_else(|e| panic!("读 {word:#010x}：{e}"));
        assert!(p.done());
        assert_eq!(t.asm_print(&ctx, &ssa, &AsmPrinter::new()).unwrap(), asm, "{word:#010x} 的汇编");
        assert_eq!(mc(&t, &ctx, &ssa).unwrap(), bytes, "{word:#010x} 重新编码");
    }
}

/// 每条汇编都读不进来
pub(super) fn rejects_asm<T>(cases: &[&str])
where
    T: for<'a> AsmParse<'a>,
{
    let ctx = Context::new();
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.cfg().top();
    for &asm in cases {
        let mut p = AsmCursor::new(asm, top);
        assert!(T::asm_parse(&ctx, &mut ssa, &mut p).is_err(), "`{asm}` 不该读进来");
    }
}

/// 注册了 C 扩展的方言集合
pub(super) fn c_dialects() -> crate::Dialects {
    let mut r = super::Riscv::<super::Rv64>::default();
    r.register_c();
    let mut ds = crate::Dialects::new();
    ds.add(r);
    ds
}

/// RV32 且注册了 C 扩展的方言集合
pub(super) fn c_dialects_rv32() -> crate::Dialects {
    let mut r = super::Riscv::<super::Rv32>::default();
    r.register_c();
    let mut ds = crate::Dialects::new();
    ds.add(r);
    ds
}

/// 注册了 C 扩展时的单条编码
pub(super) fn mc_c<T: MCPrint>(t: &T, ctx: &Context, ssa: &StaticSingleAssignment<'_>) -> Result<alloc::vec::Vec<u8>, PrintError> {
    mc_in(&c_dialects(), t, ctx, ssa)
}

/// 在方言集合 `ds` 里的单条编码
fn mc_in<T: MCPrint>(ds: &crate::Dialects, t: &T, ctx: &Context, ssa: &StaticSingleAssignment<'_>) -> Result<alloc::vec::Vec<u8>, PrintError> {
    let mut out = McOut::with_dialects(ds);
    t.mc_print(ctx, ssa, &mut out)?;
    Ok(out.into_parts().0)
}

/// 基础 op 的压缩：每项 `(汇编, 机器码)`（参考 llvm-mc -mattr=+c）：注册了 C 扩展时汇编编成该机器码，
/// 没注册时编成 4 字节
pub(super) fn check_rvc<T>(cases: &[(&str, &[u8])])
where
    T: for<'a> AsmParse<'a> + MCPrint,
{
    check_rvc_in::<T>(&c_dialects(), cases);
}

/// 同 [`check_rvc`]，RV32（`Riscv<Rv32>` + `register_c`）
pub(super) fn check_rvc_rv32<T>(cases: &[(&str, &[u8])])
where
    T: for<'a> AsmParse<'a> + MCPrint,
{
    check_rvc_in::<T>(&c_dialects_rv32(), cases);
}

fn check_rvc_in<T>(ds: &crate::Dialects, cases: &[(&str, &[u8])])
where
    T: for<'a> AsmParse<'a> + MCPrint,
{
    let ctx = Context::new();
    for &(asm, bytes) in cases {
        let mut cfg = ControlFlowGraph::new(&ctx);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let top = ssa.cfg().top();
        let mut p = AsmCursor::new(asm, top);
        let t = T::asm_parse(&ctx, &mut ssa, &mut p).unwrap_or_else(|e| panic!("读 `{asm}`：{e}"));
        assert_eq!(mc_in(ds, &t, &ctx, &ssa).unwrap(), bytes, "`{asm}` 的编码（注册了 C）");
        assert_eq!(mc(&t, &ctx, &ssa).unwrap().len(), 4, "`{asm}` 没注册 C 时应为 4 字节");
    }
}

/// 压缩指令 op：每项 `(汇编, 机器码)`：汇编读入 → 编码等于机器码；机器码读入 → 打印等于汇编、再编码不变；
/// 建成 op 后 `TryFrom` 取回的结构体不变
pub(super) fn check_c<T>(cases: &[(&str, &[u8])])
where
    T: Op + for<'a> AsmParse<'a> + AsmPrint + for<'a> MCParse<'a> + MCPrint + PartialEq + Debug,
{
    let ctx = Context::new();
    for &(asm, bytes) in cases {
        let mut cfg = ControlFlowGraph::new(&ctx);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let top = ssa.cfg().top();
        let mut p = AsmCursor::new(asm, top);
        let t = T::asm_parse(&ctx, &mut ssa, &mut p).unwrap_or_else(|e| panic!("读 `{asm}`：{e}"));
        assert_eq!(mc(&t, &ctx, &ssa).unwrap(), bytes, "`{asm}` 的编码");
        let op = ssa.create(t.to_op(ssa.cfg().interners()));
        ssa.op_mut(op).insert(At::End(top));
        assert_eq!(ssa.op(op).get::<T>().as_ref(), Some(&t), "`{asm}` 建成 op 后取回");

        let mut cfg = ControlFlowGraph::new(&ctx);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let top = ssa.cfg().top();
        let mut p = McCursor::new(bytes, top);
        let t = T::mc_parse(&ctx, &mut ssa, &mut p).unwrap_or_else(|e| panic!("读 {bytes:02X?}：{e}"));
        assert!(p.done(), "{bytes:02X?} 没读完");
        assert_eq!(t.asm_print(&ctx, &ssa, &AsmPrinter::new()).unwrap(), asm, "{bytes:02X?} 的汇编");
        assert_eq!(mc(&t, &ctx, &ssa).unwrap(), bytes, "{bytes:02X?} 重新编码");
    }
}

/// 每个 16 位字（保留 / 提示编码）都读不进来
pub(super) fn rejects_c<T>(words: &[u16])
where
    T: for<'a> MCParse<'a>,
{
    let ctx = Context::new();
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.cfg().top();
    for w in words {
        let b = w.to_le_bytes();
        assert!(T::mc_parse(&ctx, &mut ssa, &mut McCursor::new(&b, top)).is_err(), "{w:#06x} 不该读进来");
    }
}
