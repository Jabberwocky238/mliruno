//! `aarch64.ubfm`：UBFM，`ubfm <Rd>, <Rn>, #immr, #imms`；别名 `lsl`、`lsr`、`ubfiz`、`ubfx`、`uxtb`、`uxth`。
//!
//! 编码与共用实现见 `bitfield.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::bitfield::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// UBFM
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ubfm {
    /// 操作数 Rn（编号 31 为零寄存器）
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    pub rd: Gpr,
    /// 循环右移量
    pub immr: u8,
    /// 源位域最高位
    pub imms: u8,
}

const FORM: Form = Form {
    op: "aarch64.ubfm",
    mnemonic: "ubfm",
    opc: 2,
};

impl From<Fields> for Ubfm {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rd: f.rd,
            immr: f.immr,
            imms: f.imms,
        }
    }
}

impl Ubfm {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rd: self.rd,
            immr: self.immr,
            imms: self.imms,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for Ubfm {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "ubfm";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Ubfm {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Ubfm {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Ubfm {
    const MNEMONICS: &'static [&'static str] = &["ubfm", "lsl", "lsr", "ubfiz", "ubfx", "uxtb", "uxth"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Ubfm {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Ubfm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Ubfm {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Ubfm>(&[
            ("ubfx x0, x1, #3, #8", 0xD343_2820),
            ("lsl x19, x20, #3", 0xD37D_F293),
            ("lsl w21, w22, #31", 0x5301_02D5),
            ("lsr x23, x24, #7", 0xD347_FF17),
            ("ubfiz w25, w26, #2, #6", 0x531E_1759),
            ("ubfx x27, x28, #4, #12", 0xD344_3F9B),
            ("uxtb w0, w1", 0x5300_1C20),
            ("uxth w2, w3", 0x5300_3C62),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ubfm>(&["uxtb x0, w1", "lsl w0, w1, #32", "ubfx w0, w1, #31, #2", "asr x0, x1, #1"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Ubfm {}
impl crate::MemAccess for Ubfm {}
