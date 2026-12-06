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

        let mut ssa = SsaCfg::new();
        let top = ssa.top();
        let mut p = AsmCursor::new(asm, top);
        let t = T::asm_parse(&ctx, &mut ssa, &mut p).unwrap_or_else(|e| panic!("读 `{asm}`：{e}"));
        assert_eq!(mc(&t, &ctx, &ssa).unwrap(), bytes, "`{asm}` 的编码");
        let op = ssa.create(alloc::format!("{}.{}", T::DIALECT, T::NAME), t.state());
        ssa.insert(op, At::End(top));
        assert_eq!(ssa.get::<T>(op).as_ref(), Some(&t), "`{asm}` 建成 op 后取回");

        let mut ssa = SsaCfg::new();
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
    let mut ssa = SsaCfg::new();
    let top = ssa.top();
    for &asm in cases {
        let mut p = AsmCursor::new(asm, top);
        assert!(T::asm_parse(&ctx, &mut ssa, &mut p).is_err(), "`{asm}` 不该读进来");
    }
}

/// 开 C 扩展的单条编码
pub(super) fn mc_c<T: MCPrint>(t: &T, ctx: &Context, ssa: &SsaCfg<'_>) -> Result<alloc::vec::Vec<u8>, PrintError> {
    let mut out = McOut::with_features(super::rvc::C);
    t.mc_print(ctx, ssa, &mut out)?;
    Ok(out.into_parts().0)
}

/// 方言开 C 扩展时，每项 `(汇编, 机器码, 读回的汇编)`（参考 llvm-mc -mattr=+c）：
/// 汇编读入 → 编码等于机器码；机器码读入 → 打印等于"读回的汇编"、再编码不变；
/// 不开 C 时同一条汇编编成 4 字节（`c.` 写法则编不出）。
pub(super) fn check_rvc<T>(cases: &[(&str, &[u8], &str)])
where
    T: for<'a> Op<'a> + for<'a> AsmParse<'a> + AsmPrint + for<'a> MCParse<'a> + MCPrint + PartialEq + Debug,
{
    let ctx = Context::new();
    for &(asm, bytes, back) in cases {
        let mut ssa = SsaCfg::new();
        let top = ssa.top();
        let mut p = AsmCursor::new(asm, top);
        let t = T::asm_parse(&ctx, &mut ssa, &mut p).unwrap_or_else(|e| panic!("读 `{asm}`：{e}"));
        assert_eq!(mc_c(&t, &ctx, &ssa).unwrap(), bytes, "`{asm}` 的编码");
        let plain = mc(&t, &ctx, &ssa);
        if asm.starts_with("c.") {
            assert!(plain.is_err(), "`{asm}` 不开 C 应编不出");
        } else {
            assert_eq!(plain.unwrap().len(), 4, "`{asm}` 不开 C 应为 4 字节");
        }
        let op = ssa.create(alloc::format!("{}.{}", T::DIALECT, T::NAME), t.state());
        ssa.insert(op, At::End(top));
        assert_eq!(ssa.get::<T>(op).as_ref(), Some(&t), "`{asm}` 建成 op 后取回");

        let mut ssa = SsaCfg::new();
        let top = ssa.top();
        let mut p = McCursor::new(bytes, top).with_features(super::rvc::C);
        let t = T::mc_parse(&ctx, &mut ssa, &mut p).unwrap_or_else(|e| panic!("读 {bytes:02X?}：{e}"));
        assert!(p.done(), "{bytes:02X?} 没读完");
        assert_eq!(t.asm_print(&ctx, &ssa, &AsmPrinter::new()).unwrap(), back, "{bytes:02X?} 的汇编");
        assert_eq!(mc_c(&t, &ctx, &ssa).unwrap(), bytes, "{bytes:02X?} 重新编码");
        // 不开 C：16 位指令读不进来
        if bytes.len() == 2 {
            let mut ssa = SsaCfg::new();
            let top = ssa.top();
            let mut p = McCursor::new(bytes, top);
            assert!(T::mc_parse(&ctx, &mut ssa, &mut p).is_err(), "{bytes:02X?} 不开 C 不该读进来");
        }
    }
}
