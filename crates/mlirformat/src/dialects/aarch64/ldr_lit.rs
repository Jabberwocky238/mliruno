//! `aarch64.ldr_lit`：LDR (literal)，`ldr <Wt|Xt>, <label>`。
//!
//! 编码与共用实现见 `ldlit.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState};

use super::ldlit::{Fields, Form};
use super::ldlit::Kind;
use super::symbol::PcRel;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LDR (literal)
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LdrLit {
    /// 结果 Rt 的寄存器（编号 31 为零寄存器）
    pub rt: Gpr,
    /// 目标：符号或已知字节偏移
    pub target: PcRel,
}

const FORM: Form = Form { op: "aarch64.ldr_lit", mnemonic: "ldr", kind: Kind::Ldr };

impl From<Fields> for LdrLit {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, target: f.target }
    }
}

impl LdrLit {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, target: self.target.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for LdrLit {
    const NAME: &str = "ldr_lit";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for LdrLit {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for LdrLit {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for LdrLit {
    const MNEMONICS: &'static [&'static str] = &["ldr"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdrLit {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for LdrLit {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(), (0xFF00_0000, 0x5800_0000)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdrLit {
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
        check_asm_mc::<LdrLit>(&[
            ("ldr x0, #8", 0x5800_0040),
            ("ldr w1, #-4", 0x18FF_FFE1),
            ("ldr x3, #-1048576", 0x5880_0003),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdrLit>(&["ldr x0, #6", "ldr x0, #1048576", "ldr x0, 1foo"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for LdrLit {}
impl crate::MemAccess for LdrLit {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::read_any())
    }
}
