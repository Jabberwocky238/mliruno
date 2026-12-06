//! `aarch64.ldr_fp`：LDR（浮点 / SIMD，无符号偏移）：取一个 b / h / s / d / q 寄存器，`ldr <Vt>, [x1, #8]`。
//!
//! 编码与共用实现见 `fpldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fpldst::{Fields, Form};
use super::ldst_imm::Mode;
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LDR（浮点 / SIMD，无符号偏移）：取一个 b / h / s / d / q 寄存器
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LdrFp {
    /// 取到的 Rt（浮点 / SIMD 寄存器）
    pub rt: Fpr,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form { op: "aarch64.ldr_fp", mnemonic: "ldr", unscaled: "ldur", store: false, mode: Mode::Uimm };

impl From<Fields> for LdrFp {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, rn: f.rn, offset: f.offset }
    }
}

impl LdrFp {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, rn: self.rn, offset: self.offset, ..Fields::default() }
    }
}

impl<'a> Op<'a> for LdrFp {
    const NAME: &str = "ldr_fp";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for LdrFp {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for LdrFp {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for LdrFp {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for LdrFp {
    const MNEMONICS: &'static [&'static str] = &["ldr"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdrFp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for LdrFp {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdrFp {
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
        check_asm_mc::<LdrFp>(&[
            ("ldr s0, [x1]", 0xBD40_0020),
            ("ldr d0, [x1, #8]", 0xFD40_0420),
            ("ldr q0, [sp, #16]", 0x3DC0_07E0),
            ("ldr b0, [x1, #1]", 0x3D40_0420),
            ("ldr h0, [x1, #2]", 0x7D40_0420),
            ("ldr q31, [x30, #65520]", 0x3DFF_FFDF),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdrFp>(&["ldr x0, [x1, #8]", "ldr d0, [w1]", "ldr d0, [x1, #4]", "ldr q0, [x1, #65536]"]);
    }
}
