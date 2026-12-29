//! `riscv.ld`：LD，`ld rd, offset(rs1)`。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_ld::CLd;
use super::c_ldsp::CLdsp;
use super::rvc::Rvc;
use super::ldst::{Fields, Form};
use super::reg::Gpr;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, ImmIn, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// LD：取双字
#[mlir::op(
    "riscv.ld",
    format = "$rs1 `` $offset (`(` $pair^ `)`)? attr-dict `:` type($rs1) (`,` type($pair)^)? `->` type($rd)",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct Ld {
    /// 基址 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
    /// `%pcrel_lo` 配对的 `auipc` 的结果（`offset` 为 [`Lo12::PcrelLo`] 时才有）
    #[dtype(reg = Gpr, when = offset)]
    pub pair: Option<ValueId>,
}

const FORM: Form = Form { op: "riscv.ld", mnemonic: "ld", funct3: 3, store: false, fp: false };

impl From<Fields> for Ld {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, offset: f.offset, pair: f.pair, ..Self::default() }
    }
}

impl Ld {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, offset: self.offset.clone(), pair: self.pair, ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for Ld {
    const MNEMONICS: &'static [&'static str] = &["ld"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Ld {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Ld {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Ld {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        if let Lo12::Imm(v) = self.offset {
            let (rs1, imm) = (self.rs1, v);
            if c.put(CLd { rs1, rd: self.rd.into(), imm: ImmIn(imm), ..Default::default() })
                || (c.is(rs1, Gpr::SP) && c.put(CLdsp { rs1, rd: self.rd.into(), imm: ImmIn(imm), ..Default::default() }))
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Ld>(&[
            ("ld ra, 8(sp)", 0x0081_3083),
            ("ld a0, -2048(a1)", 0x8005_B503),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ld>(&["ld a0, 2048(a1)", "ld a0, a1"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Ld>(&[
            ("ld a0, 0(a1)", &[0x88, 0x61]),
            ("ld a0, 248(a1)", &[0xE8, 0x7D]),
            ("ld a0, 8(sp)", &[0x22, 0x65]),
            ("ld ra, 504(sp)", &[0xFE, 0x70]),
            ("ld a0, 4(a1)", &[0x03, 0xB5, 0x45, 0x00]),
        ]);
    }
}
impl crate::MemAccess for Ld {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![FORM.access(self.rs1, &self.offset)])
    }
}
