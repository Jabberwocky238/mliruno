//! `riscv.addi`：ADDI，`addi rd, rs1, imm`。
//!
//! 编码与共用实现见 `itype.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_nop::CNop;
use super::c_addi::CAddi;
use super::c_li::CLi;
use super::c_addi16sp::CAddi16sp;
use super::c_addi4spn::CAddi4spn;
use super::c_mv::CMv;
use super::rvc::Rvc;
use super::itype::{Fields, Form, Alias};
use super::reg::Gpr;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, ImmIn, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// ADDI：加立即数
#[mlir::op(
    "riscv.addi",
    format = "$rs1 `` $imm (`(` $pair^ `)`)? attr-dict `:` type($rs1) (`,` type($pair)^)? `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Addi {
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

const FORM: Form = Form { op: "riscv.addi", mnemonic: "addi", aliases: &[Alias::Nop, Alias::Li, Alias::Imm("mv", 0)], funct3: 0, word: false };

impl From<Fields> for Addi {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, imm: f.imm, pair: f.pair, ..Self::default() }
    }
}

impl Addi {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, imm: self.imm.clone(), pair: self.pair }
    }
}

impl<'a> AsmParse<'a> for Addi {
    const MNEMONICS: &'static [&'static str] = &["addi", "nop", "li", "mv"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Addi {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Addi {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Addi {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        if let Lo12::Imm(v) = self.imm {
            let (rs1, rd) = (self.rs1, self.rd);
            let (zero, sp) = (c.is(rs1, Gpr::ZERO), c.is(rs1, Gpr::SP));
            if (zero && rd == Gpr::ZERO && v == 0 && c.put(CNop::default()))
                || c.put(CAddi { rs1, rd: rd.into(), imm: ImmIn(v), ..Default::default() })
                || (zero && c.put(CLi { rd: rd.into(), imm: ImmIn(v), ..Default::default() }))
                || (sp && rd == Gpr::SP && c.put(CAddi16sp { rs1, rd: rd.into(), imm: ImmIn(v), ..Default::default() }))
                || (sp && c.put(CAddi4spn { rs1, rd: rd.into(), imm: ImmIn(v), ..Default::default() }))
                || (v == 0 && c.put(CMv { rs2: rs1, rd: rd.into(), ..Default::default() }))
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
    use mlircontext::ControlFlowGraph;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Addi>(&[
            ("addi a0, a1, -16", 0xFF05_8513),
            ("li a0, 5", 0x0050_0513),
            ("mv a0, a1", 0x0005_8513),
            ("nop", 0x0000_0013),
            ("mv zero, a0", 0x0005_0013),
            ("addi a0, a1, 2047", 0x7FF5_8513),
            ("li a0, -2048", 0x8000_0513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Addi>(&["addi a0, a1, 2048", "addi a0, a1"]);
    }

    /// `addi rd, rs, 0` 同 llvm-mc 编成 `c.mv`（读回是 `add` op，不在下面的往返里）
    #[test]
    fn compressed_mv() {
        let ctx = Context::new();
        let mut cfg = ControlFlowGraph::new(&ctx);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let top = ssa.cfg().top();
        let t = Addi::asm_parse(&ctx, &mut ssa, &mut AsmCursor::new("addi a0, a1, 0", top)).unwrap();
        assert_eq!(crate::dialects::riscv::test_util::mc_c(&t, &ctx, &ssa).unwrap(), [0x2E, 0x85]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Addi>(&[
            ("addi a0, a0, 1", &[0x05, 0x05]),
            ("addi sp, sp, 16", &[0x41, 0x01]),
            ("addi sp, sp, -512", &[0x01, 0x71]),
            ("addi a0, sp, 16", &[0x08, 0x08]),
            ("addi a0, zero, 5", &[0x15, 0x45]),
            ("addi zero, zero, 0", &[0x01, 0x00]),
            ("addi a0, a1, 1", &[0x13, 0x85, 0x15, 0x00]),
            ("addi a0, a0, 100", &[0x13, 0x05, 0x45, 0x06]),
        ]);
    }
}
