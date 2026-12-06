//! `riscv.addiw`：ADDIW，`addiw rd, rs1, imm`。
//!
//! 编码与共用实现见 `itype.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::itype::{Fields, Form, Alias};
use super::reg::Gpr;
use super::symbol::Lo12;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// ADDIW：低 32 位加立即数，结果符号扩展
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Addiw {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 12 位有符号立即数，或 `%lo(..)` 符号
    pub imm: Lo12,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.addiw", mnemonic: "addiw", aliases: &[Alias::Imm("sext.w", 0)], funct3: 0, word: true, rvc: &[Rvc::Addiw] };

impl From<Fields> for Addiw {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, imm: f.imm, c: f.c }
    }
}

impl Addiw {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, imm: self.imm.clone(), c: self.c }
    }
}

impl<'a> Op<'a> for Addiw {
    const NAME: &str = "addiw";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Addiw {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Addiw {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Addiw {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Addiw {
    const MNEMONICS: &'static [&'static str] = &["addiw", "sext.w", "c.addiw"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Addiw {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Addiw {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(), Rvc::Addiw.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Addiw {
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
            ("addiw a0, a0, 1", &[0x05, 0x25], "addiw a0, a0, 1"),
            ("addiw a0, a0, 0", &[0x01, 0x25], "sext.w a0, a0"),
            ("addiw a0, a1, 0", &[0x1B, 0x85, 0x05, 0x00], "sext.w a0, a1"),
            ("addiw a0, a1, 3", &[0x1B, 0x85, 0x35, 0x00], "addiw a0, a1, 3"),
            ("c.addiw a0, -1", &[0x7D, 0x35], "addiw a0, a0, -1"),
        ]);
    }
}
