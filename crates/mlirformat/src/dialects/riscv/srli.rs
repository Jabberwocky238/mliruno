//! `riscv.srli`：SRLI，`srli rd, rs1, shamt`。
//!
//! 编码与共用实现见 `shift.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_srli::CSrli;
use super::rvc::Rvc;
use super::reg::Gpr;
use super::shift::Form;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, ImmIn, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, UImm};

/// SRLI：逻辑右移立即数
#[mlir::op(
    "riscv.srli",
    format = "$rs1 ` ` `[` `shamt` `=` $shamt `]` attr-dict `:` type($rs1) `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Srli {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 移位量
    pub shamt: UImm<6>,
}

const FORM: Form = Form { op: "riscv.srli", mnemonic: "srli", funct3: 5, arith: false, rv32: false };

impl<'a> AsmParse<'a> for Srli {
    const MNEMONICS: &'static [&'static str] = &["srli"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs1, rd, shamt)| Self { rs1, rd, shamt: UImm(shamt.into()), ..Self::default() })
    }
}

impl AsmPrint for Srli {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(self.rs1, self.rd, self.shamt.0, ssa)
    }
}

impl<'a> MCParse<'a> for Srli {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(|(rs1, rd, shamt)| Self { rs1, rd, shamt: UImm(shamt.into()), ..Self::default() })
    }
}

impl MCPrint for Srli {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        if c.put(CSrli { rs1: self.rs1, rd: self.rd.into(), imm: ImmIn(i64::from(self.shamt.0)), ..Default::default() }) {
            return Ok(());
        }
        FORM.mc_print(self.rs1, self.rd, self.shamt.0, ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, check_rvc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Srli>(&[
            ("srli a0, a1, 1", 0x0015_D513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Srli>(&["srli a0, a1, 64", "srli a0, a1, -1"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Srli>(&[
            ("srli a0, a0, 3", &[0x0D, 0x81]),
            ("srli a5, a5, 40", &[0xA1, 0x93]),
            ("srli t0, t0, 1", &[0x93, 0xD2, 0x12, 0x00]),
        ]);
    }
}
