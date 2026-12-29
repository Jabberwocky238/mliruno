//! `riscv.addiw`：ADDIW，`addiw rd, rs1, imm`。
//!
//! 编码与共用实现见 `itype.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_addiw::CAddiw;
use super::rvc::Rvc;
use super::itype::{Fields, Form, Alias};
use super::reg::Gpr;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, ImmIn, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// ADDIW：低 32 位加立即数，结果符号扩展
#[mlir::op(
    "riscv.addiw",
    format = "$rs1 `` $imm (`(` $pair^ `)`)? attr-dict `:` type($rs1) (`,` type($pair)^)? `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Addiw {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 12 位有符号立即数，或 `%lo(..)` 符号
    pub imm: Lo12,
    /// `%pcrel_lo` 配对的 `auipc` 的结果（`imm` 为 [`Lo12::PcrelLo`] 时才有）
    #[dtype(reg = Gpr, when = imm)]
    pub pair: Option<ValueId>,
}

const FORM: Form = Form { op: "riscv.addiw", mnemonic: "addiw", aliases: &[Alias::Imm("sext.w", 0)], funct3: 0, word: true };

impl From<Fields> for Addiw {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, imm: f.imm, pair: f.pair, ..Self::default() }
    }
}

impl Addiw {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, imm: self.imm.clone(), pair: self.pair }
    }
}

impl<'a> AsmParse<'a> for Addiw {
    const MNEMONICS: &'static [&'static str] = &["addiw", "sext.w"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Addiw {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Addiw {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Addiw {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        if let Lo12::Imm(v) = self.imm
            && c.put(CAddiw { rs1: self.rs1, rd: self.rd.into(), imm: ImmIn(v), ..Default::default() })
        {
            return Ok(());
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
        check_asm_mc::<Addiw>(&[
            ("sext.w a0, a1", 0x0005_851B),
            ("addiw a0, a1, 7", 0x0075_851B),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Addiw>(&["addiw a0, a1, 2048", "addiw a0, a1"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Addiw>(&[
            ("addiw a0, a0, 1", &[0x05, 0x25]),
            ("addiw a0, a0, 0", &[0x01, 0x25]),
            ("addiw a0, a1, 0", &[0x1B, 0x85, 0x05, 0x00]),
            ("addiw a0, a1, 3", &[0x1B, 0x85, 0x35, 0x00]),
        ]);
    }
}
