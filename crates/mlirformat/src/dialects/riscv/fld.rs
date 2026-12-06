//! `riscv.fld`：FLD，`fld rd, offset(rs1)`（数据在浮点寄存器）。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::ldst::{Fields, Form};
use super::reg::Fpr;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FLD：取双精度
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fld {
    /// 基址 rs1
    pub rs1: ValueId,
    /// 结果 rd 的浮点寄存器
    pub rd: Fpr,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
}

const FORM: Form = Form { op: "riscv.fld", mnemonic: "fld", funct3: 3, store: false, fp: true };

impl From<Fields<Fpr>> for Fld {
    fn from(f: Fields<Fpr>) -> Self {
        Self { rs1: f.rs1, rd: f.rd, offset: f.offset }
    }
}

impl Fld {
    fn fields(&self) -> Fields<Fpr> {
        Fields { rs1: self.rs1, rd: self.rd, offset: self.offset.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for Fld {
    const NAME: &str = "fld";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fld {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fld {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fld {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fld {
    const MNEMONICS: &'static [&'static str] = &["fld"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fld {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fld {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fld {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Fld>(&[
            ("fld fa0, 8(a1)", 0x0085_B507),
            ("fld fs0, -16(sp)", 0xFF01_3407),
            ("fld ft11, -2048(a0)", 0x8005_3F87),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fld>(&["fld a0, 8(a1)", "fld fa0, 2048(a1)"]);
    }
}
