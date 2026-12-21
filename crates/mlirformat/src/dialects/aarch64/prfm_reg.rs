//! `aarch64.prfm_reg`：PRFM (register)，`prfm <prfop>, [<Xn|SP>, <Rm>{, <extend> {#3}}]`。
//!
//! 编码与共用实现见 `prefetch.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::prefetch::{Fields, Form};
use super::prefetch::Mode;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// PRFM (register)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PrfmReg {
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 偏移寄存器 Rm
    pub rm: ValueId,
    /// 预取操作（0..32）
    pub prfop: u8,
    /// 扩展方式：2 uxtw，3 lsl，6 sxtw，7 sxtx
    pub option: u8,
    /// 偏移左移 3
    pub shift: bool,
}

const FORM: Form = Form { op: "aarch64.prfm_reg", mode: Mode::Reg };

impl From<Fields> for PrfmReg {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rm: f.rm, prfop: f.prfop, option: f.option, shift: f.shift }
    }
}

impl PrfmReg {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rm: self.rm, prfop: self.prfop, option: self.option, shift: self.shift, ..Fields::default() }
    }
}

impl<'a> Op<'a> for PrfmReg {
    const NAME: &str = "prfm_reg";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for PrfmReg {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for PrfmReg {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for PrfmReg {
    const MNEMONICS: &'static [&'static str] = &["prfm"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for PrfmReg {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for PrfmReg {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for PrfmReg {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<PrfmReg>(&[
            ("prfm pldl1keep, [x0, x1]", 0xF8A1_6800),
            ("prfm pldl1keep, [x0, x1, lsl #3]", 0xF8A1_7800),
            ("prfm pldl1keep, [x0, w1, uxtw]", 0xF8A1_4800),
            ("prfm pldl1keep, [x0, w1, sxtw #3]", 0xF8A1_D800),
            ("prfm pldl1keep, [x0, x1, sxtx]", 0xF8A1_E800),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<PrfmReg>(&["prfm pldl1keep, [x0, w1]", "prfm pldl1keep, [x0, x1, lsl #2]", "prfm pldl1keep, [x0, x1, uxtw]"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for PrfmReg {}
impl crate::MemAccess for PrfmReg {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::prefetch())
    }
}
