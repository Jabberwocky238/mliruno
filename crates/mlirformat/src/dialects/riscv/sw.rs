//! `riscv.sw`：SW，`sw rs2, offset(rs1)`。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_sw::CSw;
use super::c_swsp::CSwsp;
use super::reg::Gpr;
use super::rvc::Rvc;
use super::ldst::{Fields, Form};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, ImmIn, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// SW：存字
#[mlir::op(
    "riscv.sw",
    format = "$data `,` $rs1 `` $offset (`(` $pair^ `)`)? attr-dict `:` type($data) `,` type($rs1) (`,` type($pair)^)? `->` `(` `)`",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct Sw {
    /// 存的数据 rs2
    #[dtype(reg = Gpr)]
    pub data: ValueId,
    /// 基址 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
    /// `%pcrel_lo` 配对的 `auipc` 的结果（`offset` 为 [`Lo12::PcrelLo`] 时才有）
    #[dtype(reg = Gpr, when = offset)]
    pub pair: Option<ValueId>,
}

const FORM: Form = Form { op: "riscv.sw", mnemonic: "sw", funct3: 2, store: true, fp: false };

impl From<Fields> for Sw {
    fn from(f: Fields) -> Self {
        Self { data: f.data, rs1: f.rs1, offset: f.offset, pair: f.pair, ..Self::default() }
    }
}

impl Sw {
    fn fields(&self) -> Fields {
        Fields { data: self.data, rs1: self.rs1, offset: self.offset.clone(), pair: self.pair, ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for Sw {
    const MNEMONICS: &'static [&'static str] = &["sw"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Sw {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Sw {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Sw {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        if let Lo12::Imm(v) = self.offset {
            let (rs1, imm) = (self.rs1, v);
            if c.put(CSw { rs1, data: self.data, imm: ImmIn(imm), ..Default::default() })
                || (c.is(rs1, Gpr::SP) && c.put(CSwsp { rs1, data: self.data, imm: ImmIn(imm), ..Default::default() }))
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
        check_asm_mc::<Sw>(&[
            ("sw a0, 2047(a1)", 0x7EA5_AFA3),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sw>(&["sw a0, -2049(a1)"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Sw>(&[
            ("sw a0, 0(a1)", &[0x88, 0xC1]),
            ("sw a0, 124(a1)", &[0xE8, 0xDD]),
            ("sw a0, 4(sp)", &[0x2A, 0xC2]),
            ("sw zero, 4(sp)", &[0x02, 0xC2]),
            ("sw a0, 2(a1)", &[0x23, 0xA1, 0xA5, 0x00]),
        ]);
    }
}
impl crate::MemAccess for Sw {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![FORM.access(self.rs1, &self.offset)])
    }
}
