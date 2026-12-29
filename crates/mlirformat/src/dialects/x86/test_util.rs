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

/// 每项 `(首选汇编, 机器码字节)`：
/// 汇编读入 → 编码等于这些字节；字节读入 → 打印等于该汇编、再编码不变；建成 op 后 `TryFrom` 取回的结构体不变。
pub(super) fn check_asm_mc<T>(cases: &[(&str, &[u8])])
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
        let printer = AsmPrinter::new();
        assert_eq!(t.asm_print(&ctx, &ssa, &printer).unwrap(), asm, "{bytes:02X?} 的汇编");
        assert_eq!(mc(&t, &ctx, &ssa).unwrap(), bytes, "{bytes:02X?} 重新编码");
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
