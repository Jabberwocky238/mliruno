//! `riscv.add`：ADD，`add rd, rs1, rs2`。
//!
//! 编码与共用实现见 `rtype.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_add::CAdd;
use super::c_mv::CMv;
use super::rvc::Rvc;
use super::reg::Gpr;
use super::rtype::Form;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// ADD：加
#[mlir::op(
    "riscv.add",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Add {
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

const FORM: Form = Form { op: "riscv.add", mnemonic: "add", aliases: &[], funct7: 0x0, funct3: 0, word: false };

impl<'a> AsmParse<'a> for Add {
    const MNEMONICS: &'static [&'static str] = &["add"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl AsmPrint for Add {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(self.rs1, self.rs2, self.rd, ssa)
    }
}

impl<'a> MCParse<'a> for Add {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl MCPrint for Add {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        let (rs1, rs2, rd) = (self.rs1, self.rs2, self.rd.into());
        if c.put(CAdd { rs1, rs2, rd, ..Default::default() })
            || c.put(CAdd { rs1: rs2, rs2: rs1, rd, ..Default::default() })
            || (c.is(rs1, Gpr::ZERO) && c.put(CMv { rs2, rd, ..Default::default() }))
            || (c.is(rs2, Gpr::ZERO) && c.put(CMv { rs2: rs1, rd, ..Default::default() }))
        {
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
        check_asm_mc::<Add>(&[
            ("add a0, a1, a2", 0x00C5_8533),
            ("add zero, t6, s11", 0x01BF_8033),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Add>(&["add a0, a1", "add a0, a1, 3"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Add>(&[
            ("add a0, a0, a1", &[0x2E, 0x95]),
            ("add a0, a1, a0", &[0x2E, 0x95]),
            ("add a0, zero, a1", &[0x2E, 0x85]),
            ("add a0, a1, zero", &[0x2E, 0x85]),
            ("add a0, a1, a2", &[0x33, 0x85, 0xC5, 0x00]),
            ("add zero, a0, a1", &[0x33, 0x00, 0xB5, 0x00]),
        ]);
    }
}
