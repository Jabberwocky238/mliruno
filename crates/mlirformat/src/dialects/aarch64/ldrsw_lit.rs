//! `aarch64.ldrsw_lit`：LDRSW (literal)，`ldrsw <Xt>, <label>`。
//!
//! 编码与共用实现见 `ldlit.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState};

use super::ldlit::{Fields, Form};
use super::ldlit::Kind;
use super::symbol::PcRel;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LDRSW (literal)
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LdrswLit {
    /// 结果 Rt 的寄存器（x，编号 31 为零寄存器）
    pub rt: Gpr,
    /// 目标：符号或已知字节偏移
    pub target: PcRel,
}

const FORM: Form = Form { op: "aarch64.ldrsw_lit", mnemonic: "ldrsw", kind: Kind::Ldrsw };

impl From<Fields> for LdrswLit {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, target: f.target }
    }
}

impl LdrswLit {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, target: self.target.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for LdrswLit {
    const NAME: &str = "ldrsw_lit";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for LdrswLit {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for LdrswLit {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for LdrswLit {
    const MNEMONICS: &'static [&'static str] = &["ldrsw"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdrswLit {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for LdrswLit {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdrswLit {
    fn mc_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<LdrswLit>(&[
            ("ldrsw x2, #1048572", 0x987F_FFE2),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdrswLit>(&["ldrsw w2, #8"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for LdrswLit {}
impl crate::MemAccess for LdrswLit {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::read_any())
    }
}
