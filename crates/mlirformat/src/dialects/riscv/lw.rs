//! `riscv.lw`：LW，`lw rd, offset(rs1)`。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::ldst::{Fields, Form};
use super::reg::Gpr;
use super::symbol::Lo12;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LW：取字，符号扩展
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lw {
    /// 基址 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.lw", mnemonic: "lw", funct3: 2, store: false, fp: false, rvc: &[Rvc::Lw, Rvc::Lwsp] };

impl From<Fields> for Lw {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, offset: f.offset, c: f.c }
    }
}

impl Lw {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, offset: self.offset.clone(), c: self.c, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Lw {
    const NAME: &str = "lw";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Lw {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Lw {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Lw {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Lw {
    const MNEMONICS: &'static [&'static str] = &["lw", "c.lw", "c.lwsp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Lw {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Lw {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(), Rvc::Lw.pattern(), Rvc::Lwsp.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Lw {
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
        check_asm_mc::<Lw>(&[
            ("lw a0, 16(a1)", 0x0105_A503),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Lw>(&["lw a0, 2048(a1)", "lw a0, a1"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Lw>(&[
            ("lw a0, 0(a1)", &[0x88, 0x41], "lw a0, 0(a1)"),
            ("lw a0, 124(a1)", &[0xE8, 0x5D], "lw a0, 124(a1)"),
            ("lw a0, 4(sp)", &[0x12, 0x45], "lw a0, 4(sp)"),
            ("lw ra, 252(sp)", &[0xFE, 0x50], "lw ra, 252(sp)"),
            ("lw a0, 2(a1)", &[0x03, 0xA5, 0x25, 0x00], "lw a0, 2(a1)"),
            ("lw a0, 128(a1)", &[0x03, 0xA5, 0x05, 0x08], "lw a0, 128(a1)"),
            ("lw t0, 0(a1)", &[0x83, 0xA2, 0x05, 0x00], "lw t0, 0(a1)"),
            ("c.lw a0, 4(a1)", &[0xC8, 0x41], "lw a0, 4(a1)"),
            ("c.lwsp ra, 8(sp)", &[0xA2, 0x40], "lw ra, 8(sp)"),
        ]);
    }
}
