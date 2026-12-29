//! `riscv.fld`：FLD，`fld rd, offset(rs1)`（数据在浮点寄存器）。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_fld::CFld;
use super::c_fldsp::CFldsp;
use super::rvc::Rvc;
use super::ldst::{Fields, Form};
use super::reg::{Fpr, Gpr};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, ImmIn, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// FLD：取双精度
#[mlir::op(
    "riscv.fld",
    format = "$rs1 `` $offset (`(` $pair^ `)`)? attr-dict `:` type($rs1) (`,` type($pair)^)? `->` type($rd)",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct Fld {
    /// 基址 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
    /// `%pcrel_lo` 配对的 `auipc` 的结果（`offset` 为 [`Lo12::PcrelLo`] 时才有）
    #[dtype(reg = Gpr, when = offset)]
    pub pair: Option<ValueId>,
}

const FORM: Form = Form { op: "riscv.fld", mnemonic: "fld", funct3: 3, store: false, fp: true };

impl From<Fields<Fpr>> for Fld {
    fn from(f: Fields<Fpr>) -> Self {
        Self { rs1: f.rs1, rd: f.rd, offset: f.offset, pair: f.pair, ..Self::default() }
    }
}

impl Fld {
    fn fields(&self) -> Fields<Fpr> {
        Fields { rs1: self.rs1, rd: self.rd, offset: self.offset.clone(), pair: self.pair, ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for Fld {
    const MNEMONICS: &'static [&'static str] = &["fld"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fld {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Fld {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fld {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        if let Lo12::Imm(v) = self.offset {
            let (rs1, imm) = (self.rs1, v);
            if c.put(CFld { rs1, rd: self.rd.into(), imm: ImmIn(imm), ..Default::default() })
                || (c.is(rs1, Gpr::SP) && c.put(CFldsp { rs1, rd: self.rd, imm: ImmIn(imm), ..Default::default() }))
            {
                return Ok(());
            }
        }
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, check_rvc, rejects_asm};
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

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Fld>(&[
            ("fld fa0, 0(a1)", &[0x88, 0x21]),
            ("fld fa0, 8(sp)", &[0x22, 0x25]),
            ("fld ft0, 0(a1)", &[0x07, 0xB0, 0x05, 0x00]),
            ("fld fs0, 16(a5)", &[0x80, 0x2B]),
        ]);
    }
}
impl crate::MemAccess for Fld {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![FORM.access(self.rs1, &self.offset)])
    }
}
