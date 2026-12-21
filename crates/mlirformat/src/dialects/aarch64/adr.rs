//! `aarch64.adr`：ADR，`adr <Xd>, <symbol>` / `adr <Xd>, #<偏移>`。
//!
//! 编码与共用实现见 `pcaddr.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState};

use super::pcaddr::{Fields, Form};
use super::reg::Gpr;
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// ADR
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Adr {
    /// 结果寄存器（只能是 x，编号 31 为零寄存器）
    pub rd: Gpr,
    /// 目标：符号或已知字节偏移
    pub target: PcRel,
}

const FORM: Form = Form { op: "aarch64.adr", mnemonic: "adr", page: false };

impl From<Fields> for Adr {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, target: f.target }
    }
}

impl Adr {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, target: self.target.clone() }
    }
}

impl<'a> Op<'a> for Adr {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "adr";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Adr {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Adr {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Adr {
    const MNEMONICS: &'static [&'static str] = &["adr"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Adr {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for Adr {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Adr {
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
        check_asm_mc::<Adr>(&[
            ("adr x0, #4", 0x1000_0020),
            ("adr x3, #-1048576", 0x1080_0003),
            ("adr x30, #1048575", 0x707F_FFFE),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Adr>(&["adr w0, #4", "adr x0, #1048576", "adr sp, #4"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Adr {}
impl crate::MemAccess for Adr {}
