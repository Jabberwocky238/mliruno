//! `riscv.ld`：LD，`ld rd, offset(rs1)`。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::ldst::{Fields, Form};
use super::reg::Gpr;
use super::symbol::Lo12;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LD：取双字
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ld {
    /// 基址 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.ld", mnemonic: "ld", funct3: 3, store: false, fp: false, rvc: &[Rvc::Ld, Rvc::Ldsp] };

impl From<Fields> for Ld {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, offset: f.offset, c: f.c }
    }
}

impl Ld {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, offset: self.offset.clone(), c: self.c, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Ld {
    const NAME: &str = "ld";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Ld {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Ld {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Ld {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Ld {
    const MNEMONICS: &'static [&'static str] = &["ld", "c.ld", "c.ldsp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Ld {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Ld {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(), Rvc::Ld.pattern(), Rvc::Ldsp.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Ld {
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
        check_asm_mc::<Ld>(&[
            ("ld ra, 8(sp)", 0x0081_3083),
            ("ld a0, -2048(a1)", 0x8005_B503),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ld>(&["ld a0, 2048(a1)", "ld a0, a1"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Ld>(&[
            ("ld a0, 0(a1)", &[0x88, 0x61], "ld a0, 0(a1)"),
            ("ld a0, 248(a1)", &[0xE8, 0x7D], "ld a0, 248(a1)"),
            ("ld a0, 8(sp)", &[0x22, 0x65], "ld a0, 8(sp)"),
            ("ld ra, 504(sp)", &[0xFE, 0x70], "ld ra, 504(sp)"),
            ("ld a0, 4(a1)", &[0x03, 0xB5, 0x45, 0x00], "ld a0, 4(a1)"),
            ("c.ld s0, 8(a5)", &[0x80, 0x67], "ld s0, 8(a5)"),
            ("c.ldsp a0, 16(sp)", &[0x42, 0x65], "ld a0, 16(sp)"),
        ]);
    }
}
