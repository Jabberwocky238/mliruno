//! `riscv.fsd`：FSD，`fsd rs2, offset(rs1)`（数据在浮点寄存器）。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::ldst::{Fields, Form};
use super::reg::Fpr;
use super::symbol::Lo12;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FSD：存双精度
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fsd {
    /// 存的数据 rs2（浮点寄存器）
    pub data: ValueId,
    /// 基址 rs1
    pub rs1: ValueId,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.fsd", mnemonic: "fsd", funct3: 3, store: true, fp: true, rvc: &[Rvc::Fsd, Rvc::Fsdsp] };

impl From<Fields<Fpr>> for Fsd {
    fn from(f: Fields<Fpr>) -> Self {
        Self { data: f.data, rs1: f.rs1, offset: f.offset, c: f.c }
    }
}

impl Fsd {
    fn fields(&self) -> Fields<Fpr> {
        Fields { data: self.data, rs1: self.rs1, offset: self.offset.clone(), c: self.c, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Fsd {
    const NAME: &str = "fsd";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fsd {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fsd {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fsd {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fsd {
    const MNEMONICS: &'static [&'static str] = &["fsd", "c.fsd", "c.fsdsp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fsd {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Fsd {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(), Rvc::Fsd.pattern(), Rvc::Fsdsp.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fsd {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, check_rvc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Fsd>(&[
            ("fsd fa0, 8(a1)", 0x00A5_B427),
            ("fsd fs0, -16(sp)", 0xFE81_3827),
            ("fsd ft11, -2048(a0)", 0x81F5_3027),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fsd>(&["fsd a0, 8(a1)", "fsd fa0, 2048(a1)"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Fsd>(&[
            ("fsd fa0, 0(a1)", &[0x88, 0xA1], "fsd fa0, 0(a1)"),
            ("fsd fa0, 8(sp)", &[0x2A, 0xA4], "fsd fa0, 8(sp)"),
            ("fsd ft0, 0(a1)", &[0x27, 0xB0, 0x05, 0x00], "fsd ft0, 0(a1)"),
            ("c.fsd fa0, 8(a1)", &[0x88, 0xA5], "fsd fa0, 8(a1)"),
            ("c.fsdsp fa0, 16(sp)", &[0x2A, 0xA8], "fsd fa0, 16(sp)"),
        ]);
    }
}
