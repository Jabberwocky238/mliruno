//! `riscv.fence`：FENCE：访存屏障，`fence pred, succ`。
//!
//! 编码与共用实现见 `system.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState};

use super::system::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FENCE：访存屏障
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fence {
    /// 之前的访问种类（i o r w 四位）
    pub pred: u8,
    /// 之后的访问种类（i o r w 四位）
    pub succ: u8,
}

const FORM: Form = Form { op: "riscv.fence", mnemonic: "fence", bits: 0x0F, fence: true, rvc: &[] };

impl From<Fields> for Fence {
    fn from(f: Fields) -> Self {
        Self { pred: f.pred, succ: f.succ }
    }
}

impl Fence {
    fn fields(&self) -> Fields {
        Fields { pred: self.pred, succ: self.succ }
    }
}

impl<'a> Op<'a> for Fence {
    const NAME: &str = "fence";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fence {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fence {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fence {
    const MNEMONICS: &'static [&'static str] = &["fence"];

    fn asm_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(p).map(Self::from)
    }
}

impl AsmPrint for Fence {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for Fence {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(p).map(Self::from)
    }
}

impl MCPrint for Fence {
    fn mc_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Fence>(&[
            ("fence", 0x0FF0_000F),
            ("fence rw, rw", 0x0330_000F),
            ("fence r, w", 0x0210_000F),
            ("fence 0, 0", 0x0000_000F),
            ("fence iorw, w", 0x0F10_000F),
            ("fence io, ow", 0x0C50_000F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fence>(&["fence wr, r", "fence x, r", "fence rw"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Fence {}
impl crate::MemAccess for Fence {}
