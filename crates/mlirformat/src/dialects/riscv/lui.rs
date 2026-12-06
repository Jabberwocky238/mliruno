//! `riscv.lui`：LUI：装入高 20 位，`lui rd, imm`（`%hi(foo)`）。
//!
//! 编码与共用实现见 `upper.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::upper::{Fields, Form};
use super::fixups::HI20;
use super::reg::Gpr;
use super::symbol::Hi20;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LUI：装入高 20 位
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lui {
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 20 位立即数，或符号
    pub imm: Hi20,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.lui", mnemonic: "lui", modifier: "hi", fixup: HI20, opcode: 0x37, rvc: &[Rvc::Lui] };

impl From<Fields> for Lui {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, imm: f.imm, c: f.c }
    }
}

impl Lui {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, imm: self.imm.clone(), c: self.c }
    }
}

impl<'a> Op<'a> for Lui {
    const NAME: &str = "lui";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Lui {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Lui {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Lui {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Lui {
    const MNEMONICS: &'static [&'static str] = &["lui", "c.lui"];

    fn asm_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(p).map(Self::from)
    }
}

impl AsmPrint for Lui {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for Lui {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(), Rvc::Lui.pattern()];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(p).map(Self::from)
    }
}

impl MCPrint for Lui {
    fn mc_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, check_rvc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Lui>(&[
            ("lui a0, 74565", 0x1234_5537),
            ("lui a0, 1048575", 0xFFFF_F537),
            ("lui a0, 0", 0x0000_0537),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Lui>(&["lui a0, 1048576", "lui a0, -1"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Lui>(&[
            ("lui a0, 1", &[0x05, 0x65], "lui a0, 1"),
            ("lui a0, 31", &[0x7D, 0x65], "lui a0, 31"),
            ("lui a0, 1048575", &[0x7D, 0x75], "lui a0, 1048575"),
            ("lui a0, 1048544", &[0x01, 0x75], "lui a0, 1048544"),
            ("lui a0, 32", &[0x37, 0x05, 0x02, 0x00], "lui a0, 32"),
            ("lui sp, 1", &[0x37, 0x11, 0x00, 0x00], "lui sp, 1"),
            ("lui zero, 1", &[0x37, 0x10, 0x00, 0x00], "lui zero, 1"),
            ("c.lui a1, 2", &[0x89, 0x65], "lui a1, 2"),
        ]);
    }
}
