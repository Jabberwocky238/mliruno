//! 单元测试共用：一条指令的 汇编 ⇄ 机器码 ⇄ op 结构体 往返核对。SDM 形式的 op 先注册进方言（只注册它自己），
//! 读写时把它的编码表设到游标 / 打印器上（与 [`Dialects`] 分派一样）。

use alloc::sync::Arc;
use core::fmt::Debug;
use core::marker::PhantomData;

use mlircontext::{At, Context, ControlFlowGraph, Op, StaticSingleAssignment};

use super::sdm::Bits64;
use super::{SdmTable, X86};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Dialect, Dialects, McCursor, McOut, MCParse, MCPrint, OpTable, OpUNO, PrintError};

/// 只注册 `T` 的 x86 方言（64 位模式）里 `T` 的编码表
pub(super) fn table<T>() -> Arc<SdmTable>
where
    T: for<'a> OpUNO<'a> + for<'a> MCParse<'a> + MCPrint,
{
    let mut d = X86::<Bits64> { ops: OpTable::new(), mode: PhantomData, codec: true };
    d.register_op::<T>();
    d.register_mc::<T>();
    let mut ds = Dialects::new();
    ds.add(d);
    let kind = ds.kind_of(&alloc::format!("{}.{}", <T as Op>::DIALECT, <T as Op>::NAME)).expect("刚注册");
    ds.sdm(kind).expect("SDM 形式的 op 有编码表")
}

/// 单条编码（`sdm`：SDM 形式的 op 的编码表）
pub(super) fn mc<T: MCPrint>(t: &T, ctx: &Context, ssa: &StaticSingleAssignment<'_>, sdm: Option<Arc<SdmTable>>) -> Result<alloc::vec::Vec<u8>, PrintError> {
    let mut out = McOut::new();
    out.set_sdm(sdm);
    t.mc_print(ctx, ssa, &mut out)?;
    Ok(out.into_parts().0)
}

/// 每项 `(首选汇编, 机器码字节)`：
/// 汇编读入 → 编码等于这些字节；字节读入 → 打印等于该汇编、再编码不变；建成 op 后 `TryFrom` 取回的结构体不变。
/// SDM 形式的 op
pub(super) fn check_asm_mc<T>(cases: &[(&str, &[u8])])
where
    T: for<'a> OpUNO<'a> + for<'a> AsmParse<'a> + AsmPrint + for<'a> MCParse<'a> + MCPrint + PartialEq + Debug,
{
    round_trip::<T>(cases, Some(table::<T>()));
}

/// 同 [`check_asm_mc`]，不是 SDM 形式的 op（向量 / AMX 的 VEX 形式等）
pub(super) fn check_asm_mc_plain<T>(cases: &[(&str, &[u8])])
where
    T: Op + for<'a> AsmParse<'a> + AsmPrint + for<'a> MCParse<'a> + MCPrint + PartialEq + Debug,
{
    round_trip::<T>(cases, None);
}

fn round_trip<T>(cases: &[(&str, &[u8])], sdm: Option<Arc<SdmTable>>)
where
    T: Op + for<'a> AsmParse<'a> + AsmPrint + for<'a> MCParse<'a> + MCPrint + PartialEq + Debug,
{
    let ctx = Context::new();
    for &(asm, bytes) in cases {
        let mut cfg = ControlFlowGraph::new(&ctx);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let top = ssa.cfg().top();
        let mut p = AsmCursor::new(asm, top);
        p.set_sdm(sdm.clone());
        let t = T::asm_parse(&ctx, &mut ssa, &mut p).unwrap_or_else(|e| panic!("读 `{asm}`：{e}"));
        assert_eq!(mc(&t, &ctx, &ssa, sdm.clone()).unwrap(), bytes, "`{asm}` 的编码");
        let op = ssa.create(t.to_op(ssa.cfg().interners()));
        ssa.op_mut(op).insert(At::End(top));
        assert_eq!(ssa.op(op).get::<T>().as_ref(), Some(&t), "`{asm}` 建成 op 后取回");

        let mut cfg = ControlFlowGraph::new(&ctx);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let top = ssa.cfg().top();
        let mut p = McCursor::new(bytes, top);
        p.set_sdm(sdm.clone());
        let t = T::mc_parse(&ctx, &mut ssa, &mut p).unwrap_or_else(|e| panic!("读 {bytes:02X?}：{e}"));
        assert!(p.done(), "{bytes:02X?} 没读完");
        let printer = AsmPrinter::new();
        printer.set_sdm(sdm.clone());
        assert_eq!(t.asm_print(&ctx, &ssa, &printer).unwrap(), asm, "{bytes:02X?} 的汇编");
        assert_eq!(mc(&t, &ctx, &ssa, sdm.clone()).unwrap(), bytes, "{bytes:02X?} 重新编码");
    }
}

/// 每条汇编都读不进来（SDM 形式的 op）
pub(super) fn rejects_asm<T>(cases: &[&str])
where
    T: for<'a> OpUNO<'a> + for<'a> AsmParse<'a> + for<'a> MCParse<'a> + MCPrint,
{
    rejects::<T>(cases, Some(table::<T>()));
}

/// 同 [`rejects_asm`]，不是 SDM 形式的 op
pub(super) fn rejects_asm_plain<T>(cases: &[&str])
where
    T: for<'a> AsmParse<'a>,
{
    rejects::<T>(cases, None);
}

fn rejects<T>(cases: &[&str], sdm: Option<Arc<SdmTable>>)
where
    T: for<'a> AsmParse<'a>,
{
    let ctx = Context::new();
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.cfg().top();
    for &asm in cases {
        let mut p = AsmCursor::new(asm, top);
        p.set_sdm(sdm.clone());
        assert!(T::asm_parse(&ctx, &mut ssa, &mut p).is_err(), "`{asm}` 不该读进来");
    }
}
