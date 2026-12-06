//! `riscv.addi`：ADDI，`addi rd, rs1, imm`。
//!
//! 编码与共用实现见 `itype.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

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
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.addi", mnemonic: "addi", aliases: &[Alias::Nop, Alias::Li, Alias::Imm("mv", 0)], funct3: 0, word: false, rvc: &[Rvc::Nop, Rvc::Addi, Rvc::Li, Rvc::Addi16sp, Rvc::Addi4spn] };

impl From<Fields> for Addi {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, imm: f.imm, c: f.c }
    }
}

impl Addi {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, imm: self.imm.clone(), c: self.c }
    }
}

impl<'a> Op<'a> for Addi {
    const NAME: &str = "addi";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Addi {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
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
    const MNEMONICS: &'static [&'static str] = &["addi", "nop", "li", "mv", "c.nop", "c.addi", "c.li", "c.addi16sp", "c.addi4spn"];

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
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(), Rvc::Nop.pattern(), Rvc::Addi.pattern(), Rvc::Li.pattern(), Rvc::Addi16sp.pattern(), Rvc::Addi4spn.pattern()];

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
    use super::super::test_util::{check_asm_mc, check_rvc, rejects_asm};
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
        let mut ssa = SsaCfg::new();
        let top = ssa.top();
        let t = Addi::asm_parse(&ctx, &mut ssa, &mut AsmCursor::new("addi a0, a1, 0", top)).unwrap();
        assert_eq!(super::super::test_util::mc_c(&t, &ctx, &ssa).unwrap(), [0x2E, 0x85]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Addi>(&[
            ("addi a0, a0, 1", &[0x05, 0x05], "addi a0, a0, 1"),
            ("addi sp, sp, 16", &[0x41, 0x01], "addi sp, sp, 16"),
            ("addi sp, sp, -512", &[0x01, 0x71], "addi sp, sp, -512"),
            ("addi a0, sp, 16", &[0x08, 0x08], "addi a0, sp, 16"),
            ("addi a0, zero, 5", &[0x15, 0x45], "li a0, 5"),
            ("addi zero, zero, 0", &[0x01, 0x00], "nop"),
            ("addi a0, a1, 1", &[0x13, 0x85, 0x15, 0x00], "addi a0, a1, 1"),
            ("addi a0, a0, 100", &[0x13, 0x05, 0x45, 0x06], "addi a0, a0, 100"),
            ("c.addi a0, 1", &[0x05, 0x05], "addi a0, a0, 1"),
            ("c.li a0, -3", &[0x75, 0x55], "li a0, -3"),
            ("c.addi16sp sp, 32", &[0x05, 0x61], "addi sp, sp, 32"),
            ("c.addi4spn a0, sp, 8", &[0x28, 0x00], "addi a0, sp, 8"),
            ("c.nop", &[0x01, 0x00], "nop"),
        ]);
    }
}
