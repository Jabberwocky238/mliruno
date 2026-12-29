//! `riscv.sub`：SUB，`sub rd, rs1, rs2`。
//!
//! 编码与共用实现见 `rtype.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_sub::CSub;
use super::rvc::Rvc;
use super::reg::Gpr;
use super::rtype::{Alias, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// SUB：减
#[mlir::op(
    "riscv.sub",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Sub {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源寄存器 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
}

const FORM: Form = Form { op: "riscv.sub", mnemonic: "sub", aliases: &[Alias { rs1: true, mnemonic: "neg" }], funct7: 0x20, funct3: 0, word: false };

impl<'a> AsmParse<'a> for Sub {
    const MNEMONICS: &'static [&'static str] = &["sub", "neg"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl AsmPrint for Sub {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(self.rs1, self.rs2, self.rd, ssa)
    }
}

impl<'a> MCParse<'a> for Sub {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl MCPrint for Sub {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        let (rs1, rs2, rd) = (self.rs1, self.rs2, self.rd.into());
        if c.put(CSub { rs1, rs2, rd, ..Default::default() }) {
            return Ok(());
        }
        FORM.mc_print(self.rs1, self.rs2, self.rd, ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, check_rvc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Sub>(&[
            ("sub a0, a1, a2", 0x40C5_8533),
            ("neg a0, a2", 0x40C0_0533),
            ("sub a0, a1, zero", 0x4005_8533),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sub>(&["sub a0, a1", "sub a0, a1, 3"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Sub>(&[
            ("sub s0, s0, s1", &[0x05, 0x8C]),
            ("sub a0, a1, a0", &[0x33, 0x85, 0xA5, 0x40]),
        ]);
    }
}
