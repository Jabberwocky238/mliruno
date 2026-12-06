//! `aarch64.ccmn_reg`：CCMN (register)，`ccmn <Rn>, <Rm>, #nzcv, <cond>`。
//!
//! 编码与共用实现见 `condcmp.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::condcmp::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// CCMN (register)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CcmnReg {
    /// 64 位比较（sf）
    pub wide: bool,
    /// 比较的 Rn（编号 31 为零寄存器）
    pub rn: ValueId,
    /// 比较的 Rm（编号 31 为零寄存器）
    pub rm: ValueId,
    /// 读入的旧条件标志
    pub flags: ValueId,
    /// 条件不成立时设的标志 0..=15
    pub nzcv: u8,
    /// 条件编码 0..=15
    pub cond: u8,
}

const FORM: Form = Form {
    op: "aarch64.ccmn_reg",
    mnemonic: "ccmn",
    sub: false,
    imm: false,
};

impl From<Fields> for CcmnReg {
    fn from(f: Fields) -> Self {
        Self {
            wide: f.wide,
            rn: f.rn,
            rm: f.rm,
            flags: f.flags,
            nzcv: f.nzcv,
            cond: f.cond,
        }
    }
}

impl CcmnReg {
    fn fields(&self) -> Fields {
        Fields {
            wide: self.wide,
            rn: self.rn,
            rm: self.rm,
            flags: self.flags,
            nzcv: self.nzcv,
            cond: self.cond,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for CcmnReg {
    const NAME: &str = "ccmn_reg";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for CcmnReg {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for CcmnReg {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for CcmnReg {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for CcmnReg {
    const MNEMONICS: &'static [&'static str] = &["ccmn"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CcmnReg {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CcmnReg {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CcmnReg {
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
        check_asm_mc::<CcmnReg>(&[("ccmn x3, x4, #15, gt", 0xBA44_C06F)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CcmnReg>(&["ccmn x0, w1, #0, eq", "ccmn x0, x1, #0"]);
    }
}
