//! `aarch64.ccmn_imm`：CCMN (immediate)，`ccmn <Rn>, #imm5, #nzcv, <cond>`。
//!
//! 编码与共用实现见 `condcmp.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::condcmp::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// CCMN (immediate)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CcmnImm {
    /// 64 位比较（sf）
    pub wide: bool,
    /// 比较的 Rn（编号 31 为零寄存器）
    pub rn: ValueId,
    /// 比较的 5 位无符号立即数
    pub imm5: u8,
    /// 读入的旧条件标志
    pub flags: ValueId,
    /// 条件不成立时设的标志 0..=15
    pub nzcv: u8,
    /// 条件编码 0..=15
    pub cond: u8,
}

const FORM: Form = Form {
    op: "aarch64.ccmn_imm",
    mnemonic: "ccmn",
    sub: false,
    imm: true,
};

impl From<Fields> for CcmnImm {
    fn from(f: Fields) -> Self {
        Self {
            wide: f.wide,
            rn: f.rn,
            imm5: f.imm5,
            flags: f.flags,
            nzcv: f.nzcv,
            cond: f.cond,
        }
    }
}

impl CcmnImm {
    fn fields(&self) -> Fields {
        Fields {
            wide: self.wide,
            rn: self.rn,
            imm5: self.imm5,
            flags: self.flags,
            nzcv: self.nzcv,
            cond: self.cond,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for CcmnImm {
    const NAME: &str = "ccmn_imm";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for CcmnImm {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for CcmnImm {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for CcmnImm {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for CcmnImm {
    const MNEMONICS: &'static [&'static str] = &["ccmn"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CcmnImm {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CcmnImm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CcmnImm {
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
        check_asm_mc::<CcmnImm>(&[("ccmn w5, #0, #8, al", 0x3A40_E8A8)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CcmnImm>(&["ccmn x0, #32, #0, eq", "ccmn x0, #1, #16, eq"]);
    }
}
