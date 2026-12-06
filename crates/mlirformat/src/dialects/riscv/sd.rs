//! `riscv.sd`：SD，`sd rs2, offset(rs1)`。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::ldst::{Fields, Form};
use super::symbol::Lo12;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SD：存双字
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sd {
    /// 存的数据 rs2
    pub data: ValueId,
    /// 基址 rs1
    pub rs1: ValueId,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.sd", mnemonic: "sd", funct3: 3, store: true, fp: false, rvc: &[Rvc::Sd, Rvc::Sdsp] };

impl From<Fields> for Sd {
    fn from(f: Fields) -> Self {
        Self { data: f.data, rs1: f.rs1, offset: f.offset, c: f.c }
    }
}

impl Sd {
    fn fields(&self) -> Fields {
        Fields { data: self.data, rs1: self.rs1, offset: self.offset.clone(), c: self.c, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Sd {
    const NAME: &str = "sd";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Sd {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Sd {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Sd {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Sd {
    const MNEMONICS: &'static [&'static str] = &["sd", "c.sd", "c.sdsp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Sd {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Sd {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(), Rvc::Sd.pattern(), Rvc::Sdsp.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Sd {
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
        check_asm_mc::<Sd>(&[
            ("sd ra, 8(sp)", 0x0011_3423),
            ("sd a0, -2048(a1)", 0x80A5_B023),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sd>(&["sd a0, -2049(a1)"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Sd>(&[
            ("sd a0, 0(a1)", &[0x88, 0xE1], "sd a0, 0(a1)"),
            ("sd a0, 248(a1)", &[0xE8, 0xFD], "sd a0, 248(a1)"),
            ("sd ra, 8(sp)", &[0x06, 0xE4], "sd ra, 8(sp)"),
            ("sd a0, 4(a1)", &[0x23, 0xB2, 0xA5, 0x00], "sd a0, 4(a1)"),
            ("c.sd s0, 8(a5)", &[0x80, 0xE7], "sd s0, 8(a5)"),
            ("c.sdsp a0, 16(sp)", &[0x2A, 0xE8], "sd a0, 16(sp)"),
        ]);
    }
}
