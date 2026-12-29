//! `riscv.xor`：XOR，`xor rd, rs1, rs2`。
//!
//! 编码与共用实现见 `rtype.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_xor::CXor;
use super::rvc::Rvc;
use super::reg::Gpr;
use super::rtype::Form;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// XOR：按位异或
#[mlir::op(
    "riscv.xor",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Xor {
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

const FORM: Form = Form { op: "riscv.xor", mnemonic: "xor", aliases: &[], funct7: 0x0, funct3: 4, word: false };

impl<'a> AsmParse<'a> for Xor {
    const MNEMONICS: &'static [&'static str] = &["xor"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl AsmPrint for Xor {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(self.rs1, self.rs2, self.rd, ssa)
    }
}

impl<'a> MCParse<'a> for Xor {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl MCPrint for Xor {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        let (rs1, rs2, rd) = (self.rs1, self.rs2, self.rd.into());
        if c.put(CXor { rs1, rs2, rd, ..Default::default() })
            || c.put(CXor { rs1: rs2, rs2: rs1, rd, ..Default::default() })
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
        check_asm_mc::<Xor>(&[
            ("xor a0, a1, a2", 0x00C5_C533),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Xor>(&["xor a0, a1", "xor a0, a1, 3"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Xor>(&[
            ("xor a0, a1, a0", &[0x2D, 0x8D]),
            ("xor a0, a0, a6", &[0x33, 0x45, 0x05, 0x01]),
        ]);
    }
}
