//! `riscv.sd`：SD，`sd rs2, offset(rs1)`。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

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
}

const FORM: Form = Form { op: "riscv.sd", mnemonic: "sd", funct3: 3, store: true, fp: false, rvc: &[Rvc::Sd, Rvc::Sdsp] };

impl From<Fields> for Sd {
    fn from(f: Fields) -> Self {
        Self { data: f.data, rs1: f.rs1, offset: f.offset }
    }
}

impl Sd {
    fn fields(&self) -> Fields {
        Fields { data: self.data, rs1: self.rs1, offset: self.offset.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for Sd {
    const NAME: &str = "sd";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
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
    const MNEMONICS: &'static [&'static str] = &["sd"];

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
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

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
    use crate::dialects::riscv::test_util::{check_asm_mc, check_rvc, rejects_asm};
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
            ("sd a0, 0(a1)", &[0x88, 0xE1]),
            ("sd a0, 248(a1)", &[0xE8, 0xFD]),
            ("sd ra, 8(sp)", &[0x06, 0xE4]),
            ("sd a0, 4(a1)", &[0x23, 0xB2, 0xA5, 0x00]),
        ]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Sd {}
impl crate::MemAccess for Sd {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![FORM.access(self.rs1, &self.offset)])
    }
}
