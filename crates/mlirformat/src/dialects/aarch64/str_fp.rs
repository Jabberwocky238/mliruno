//! `aarch64.str_fp`：STR（浮点 / SIMD，无符号偏移）：存一个 b / h / s / d / q 寄存器，`str <Vt>, [x1, #8]`。
//!
//! 编码与共用实现见 `fpldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fpldst::{Fields, Form};
use super::ldst_imm::Mode;
use super::reg::FpSize;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// STR（浮点 / SIMD，无符号偏移）：存一个 b / h / s / d / q 寄存器
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StrFp {
    /// 存入的数据（浮点 / SIMD 寄存器）
    pub data: ValueId,
    /// 数据宽度（b / h / s / d / q）
    pub size: FpSize,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form { op: "aarch64.str_fp", mnemonic: "str", unscaled: "stur", store: true, mode: Mode::Uimm };

impl From<Fields> for StrFp {
    fn from(f: Fields) -> Self {
        Self { data: f.data, size: f.size, rn: f.rn, offset: f.offset }
    }
}

impl StrFp {
    fn fields(&self) -> Fields {
        Fields { data: self.data, size: self.size, rn: self.rn, offset: self.offset, ..Fields::default() }
    }
}

impl<'a> Op<'a> for StrFp {
    const NAME: &str = "str_fp";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for StrFp {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for StrFp {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for StrFp {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for StrFp {
    const MNEMONICS: &'static [&'static str] = &["str"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for StrFp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for StrFp {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for StrFp {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<StrFp>(&[
            ("str s0, [x1, #4]", 0xBD00_0420),
            ("str d31, [sp, #32760]", 0xFD3F_FFFF),
            ("str q1, [x2, #65520]", 0x3DBF_FC41),
            ("str b0, [x1]", 0x3D00_0020),
            ("str h0, [x1, #4094]", 0x7D1F_FC20),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<StrFp>(&["str x0, [x1, #8]", "str d0, [w1]", "str d0, [x1, #4]", "str q0, [x1, #65536]"]);
    }
}
