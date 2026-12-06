//! `aarch64.ldr_fp_post`：LDR（浮点 / SIMD，后变址）：取一个 b / h / s / d / q 寄存器，`ldr <Vt>, [x1], #8`。
//!
//! 编码与共用实现见 `fpldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fpldst::{Fields, Form};
use super::ldst_imm::Mode;
use super::reg::Fpr;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LDR（浮点 / SIMD，后变址）：取一个 b / h / s / d / q 寄存器
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LdrFpPost {
    /// 取到的 Rt（浮点 / SIMD 寄存器）
    pub rt: Fpr,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 回写后的基址寄存器
    pub wb: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form { op: "aarch64.ldr_fp_post", mnemonic: "ldr", unscaled: "ldur", store: false, mode: Mode::Post };

impl From<Fields> for LdrFpPost {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, rn: f.rn, wb: f.wb, offset: f.offset }
    }
}

impl LdrFpPost {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, rn: self.rn, wb: self.wb, offset: self.offset, ..Fields::default() }
    }
}

impl<'a> Op<'a> for LdrFpPost {
    const NAME: &str = "ldr_fp_post";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for LdrFpPost {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for LdrFpPost {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for LdrFpPost {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for LdrFpPost {
    const MNEMONICS: &'static [&'static str] = &["ldr"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdrFpPost {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for LdrFpPost {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdrFpPost {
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
        check_asm_mc::<LdrFpPost>(&[
            ("ldr d1, [x2], #8", 0xFC40_8441),
            ("ldr b1, [x2], #-1", 0x3C5F_F441),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdrFpPost>(&["ldr x0, [x1], #8", "ldr d0, [w1]", "ldr d0, [x1], #256"]);
    }
}
