//! `riscv.fence`：FENCE：访存屏障，`fence pred, succ`。
//!
//! 编码与共用实现见 `system.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::system::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, UImm};

/// FENCE：访存屏障
#[mlir::op(
    "riscv.fence",
    format = "` ` `[` `pred` `=` $pred `,` `succ` `=` $succ `]` attr-dict `:` `->` `(` `)`"
)]
#[derive(PartialEq)]
pub struct Fence {
    /// 之前的访问种类（i o r w 四位）
    pub pred: UImm<4>,
    /// 之后的访问种类（i o r w 四位）
    pub succ: UImm<4>,
}

const FORM: Form = Form { op: "riscv.fence", mnemonic: "fence", bits: 0x0F, fence: true };

impl From<Fields> for Fence {
    fn from(f: Fields) -> Self {
        Self { pred: UImm(f.pred.into()), succ: UImm(f.succ.into()), ..Self::default() }
    }
}

impl Fence {
    fn fields(&self) -> Fields {
        Fields { pred: self.pred.0 as u8, succ: self.succ.0 as u8 }
    }
}

impl<'a> AsmParse<'a> for Fence {
    const MNEMONICS: &'static [&'static str] = &["fence"];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(p).map(Self::from)
    }
}

impl AsmPrint for Fence {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for Fence {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(p).map(Self::from)
    }
}

impl MCPrint for Fence {
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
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