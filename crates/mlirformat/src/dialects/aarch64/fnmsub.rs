//! `aarch64.fnmsub`：FNMSUB，`fnmsub <Rd>, <Rn>, <Rm>, <Ra>`（标量 h / s / d）。
//!
//! 编码与共用实现见 `fp3src.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fp3src::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FNMSUB：浮点乘减取负 Rn*Rm - Ra
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fnmsub {
    /// 源 Rn
    pub rn: ValueId,
    /// 源 Rm
    pub rm: ValueId,
    /// 源 Ra（加数）
    pub ra: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    pub rd: Fpr,
}

const FORM: Form = Form { op: "aarch64.fnmsub", mnemonic: "fnmsub", opcode: 3 };

impl From<Fields> for Fnmsub {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rm: f.rm, ra: f.ra, rd: f.rd }
    }
}

impl Fnmsub {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rm: self.rm, ra: self.ra, rd: self.rd }
    }
}

impl<'a> Op<'a> for Fnmsub {
    const NAME: &str = "fnmsub";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fnmsub {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fnmsub {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fnmsub {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fnmsub {
    const MNEMONICS: &'static [&'static str] = &["fnmsub"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fnmsub {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fnmsub {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fnmsub {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Fnmsub>(&[
            ("fnmsub h0, h1, h2, h3", 0x1FE2_8C20),
            ("fnmsub d0, d1, d2, d3", 0x1F62_8C20),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fnmsub>(&["fnmsub s0, s1, s2, d3", "fnmsub q0, q1, q2, q3", "fnmsub s0, s1, s2"]);
    }
}
