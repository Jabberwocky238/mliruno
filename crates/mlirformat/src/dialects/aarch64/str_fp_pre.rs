//! `aarch64.str_fp_pre`：STR（浮点 / SIMD，前变址）：存一个 b / h / s / d / q 寄存器，`str <Vt>, [x1, #8]!`。
//!
//! 编码与共用实现见 `fpldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fpldst::{Fields, Form};
use super::ldst_imm::Mode;
use super::reg::FpSize;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// STR（浮点 / SIMD，前变址）：存一个 b / h / s / d / q 寄存器
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StrFpPre {
    /// 存入的数据（浮点 / SIMD 寄存器）
    pub data: ValueId,
    /// 数据宽度（b / h / s / d / q）
    pub size: FpSize,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 回写后的基址寄存器
    pub wb: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form { op: "aarch64.str_fp_pre", mnemonic: "str", unscaled: "stur", store: true, mode: Mode::Pre };

impl From<Fields> for StrFpPre {
    fn from(f: Fields) -> Self {
        Self { data: f.data, size: f.size, rn: f.rn, wb: f.wb, offset: f.offset }
    }
}

impl StrFpPre {
    fn fields(&self) -> Fields {
        Fields { data: self.data, size: self.size, rn: self.rn, wb: self.wb, offset: self.offset, ..Fields::default() }
    }
}

impl<'a> Op<'a> for StrFpPre {
    const NAME: &str = "str_fp_pre";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for StrFpPre {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for StrFpPre {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for StrFpPre {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for StrFpPre {
    const MNEMONICS: &'static [&'static str] = &["str"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for StrFpPre {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for StrFpPre {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for StrFpPre {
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
        check_asm_mc::<StrFpPre>(&[
            ("str d0, [sp, #-16]!", 0xFC1F_0FE0),
            ("str h2, [x3, #-2]!", 0x7C1F_EC62),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<StrFpPre>(&["str x0, [x1, #8]!", "str d0, [w1]", "str d0, [x1, #256]!"]);
    }
}
