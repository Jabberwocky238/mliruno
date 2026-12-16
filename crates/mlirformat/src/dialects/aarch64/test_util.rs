//! 单元测试共用：一条指令的 汇编 ⇄ 机器码 ⇄ op 结构体 往返核对。

use core::fmt::Debug;

use mlircontext::{Context, Op};

use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, At, MCParse, MCPrint, McCursor, McOut, PrintError, SsaCfg};

/// 单条编码
pub(super) fn mc<T: MCPrint>(t: &T, ctx: &Context, ssa: &SsaCfg<'_>) -> Result<alloc::vec::Vec<u8>, PrintError> {
    let mut out = McOut::new();
    t.mc_print(ctx, ssa, &mut out)?;
    Ok(out.into_parts().0)
}

/// 每项 `(首选汇编, 机器码字)`：
/// 汇编读入 → 编码等于该字；该字读入 → 打印等于该汇编、再编码不变；建成 op 后 `TryFrom` 取回的结构体不变。
pub(super) fn check_asm_mc<T>(cases: &[(&str, u32)])
where
    T: for<'a> Op<'a> + for<'a> AsmParse<'a> + AsmPrint + for<'a> MCParse<'a> + MCPrint + PartialEq + Debug,
{
    let ctx = Context::new();
    for &(asm, word) in cases {
        let bytes = word.to_le_bytes();

        let mut ssa = SsaCfg::new(&ctx);
        let top = ssa.top();
        let mut p = AsmCursor::new(asm, top);
        let t = T::asm_parse(&ctx, &mut ssa, &mut p).unwrap_or_else(|e| panic!("读 `{asm}`：{e}"));
        assert_eq!(mc(&t, &ctx, &ssa).unwrap(), bytes, "`{asm}` 的编码");
        let op = ssa.create(alloc::format!("{}.{}", T::DIALECT, T::NAME), t.state(ssa.interners()));
        ssa.op_mut(op).insert(At::End(top));
        assert_eq!(ssa.op(op).get::<T>().as_ref(), Some(&t), "`{asm}` 建成 op 后取回");

        let mut ssa = SsaCfg::new(&ctx);
        let top = ssa.top();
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
    let mut ssa = SsaCfg::new(&ctx);
    let top = ssa.top();
    for &asm in cases {
        let mut p = AsmCursor::new(asm, top);
        assert!(T::asm_parse(&ctx, &mut ssa, &mut p).is_err(), "`{asm}` 不该读进来");
    }
}
