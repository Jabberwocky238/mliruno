//! `riscv.or`：OR，`or rd, rs1, rs2`。
//!
//! 编码与共用实现见 `rtype.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_or::COr;
use super::rvc::Rvc;
use super::reg::Gpr;
use super::rtype::Form;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// OR：按位或
#[mlir::op(
    "riscv.or",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Or {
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

const FORM: Form = Form { op: "riscv.or", mnemonic: "or", aliases: &[], funct7: 0x0, funct3: 6, word: false };

impl<'a> AsmParse<'a> for Or {
    const MNEMONICS: &'static [&'static str] = &["or"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl AsmPrint for Or {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(self.rs1, self.rs2, self.rd, ssa)
    }
}

impl<'a> MCParse<'a> for Or {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl MCPrint for Or {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        let (rs1, rs2, rd) = (self.rs1, self.rs2, self.rd.into());
        if c.put(COr { rs1, rs2, rd, ..Default::default() })
            || c.put(COr { rs1: rs2, rs2: rs1, rd, ..Default::default() })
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
        check_asm_mc::<Or>(&[
            ("or a0, a1, a2", 0x00C5_E533),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Or>(&["or a0, a1", "or a0, a1, 3"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Or>(&[
            ("or s1, s1, a2", &[0xD1, 0x8C]),
        ]);
    }
}
