//! `riscv.fsgnjn_q`：FSGNJN.Q（Q 扩展），`fsgnjn.q rd, rs1, rs2`。
//!
//! 编码与共用实现见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::frtype::{Alias, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// FSGNJN.Q：四精度符号注入（取 rs2 相反的符号）
#[mlir::op(
    "riscv.fsgnjn_q",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FsgnjnQ {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs2: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
}

const FORM: Form = Form { op: "riscv.fsgnjn_q", mnemonic: "fsgnjn.q", bits: 0x2600_1053, alias: Alias::Same("fneg.q") };

impl<'a> AsmParse<'a> for FsgnjnQ {
    const MNEMONICS: &'static [&'static str] = &["fsgnjn.q", "fneg.q"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl AsmPrint for FsgnjnQ {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(self.rs1, self.rs2, self.rd, ssa)
    }
}

impl<'a> MCParse<'a> for FsgnjnQ {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl MCPrint for FsgnjnQ {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.u32_le(FORM.mc_print(self.rs1, self.rs2, self.rd, ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+q,+zfa -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FsgnjnQ>(&[
            ("fsgnjn.q fa0, fa1, fa2", 0x26C5_9553),
            ("fneg.q fa0, fa1", 0x26B5_9553),
            ("fneg.q ft3, ft4", 0x2642_11D3),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FsgnjnQ>(&["fsgnjn.q fa0, fa1, fa2, rtz", "fneg.q fa0, fa1, fa2"]);
    }
}
