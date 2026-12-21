//! `riscv.addi`：ADDI，`addi rd, rs1, imm`。
//!
//! 编码与共用实现见 `itype.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::itype::{Fields, Form, Alias};
use super::reg::Gpr;
use super::symbol::Lo12;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// ADDI：加立即数
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Addi {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 12 位有符号立即数，或 `%lo(..)` 符号
    pub imm: Lo12,
}

const FORM: Form = Form { op: "riscv.addi", mnemonic: "addi", aliases: &[Alias::Nop, Alias::Li, Alias::Imm("mv", 0)], funct3: 0, word: false, rvc: &[Rvc::Nop, Rvc::Addi, Rvc::Li, Rvc::Addi16sp, Rvc::Addi4spn] };

impl From<Fields> for Addi {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, imm: f.imm }
    }
}

impl Addi {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, imm: self.imm.clone() }
    }
}

impl<'a> Op<'a> for Addi {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "addi";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Addi {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Addi {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Addi {
    const MNEMONICS: &'static [&'static str] = &["addi", "nop", "li", "mv"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Addi {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Addi {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Addi {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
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
        let mut ssa = SsaCfg::new(&ctx);
        let top = ssa.top();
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

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Addi {}
impl crate::MemAccess for Addi {}
