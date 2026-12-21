//! `riscv.tail`：TAIL：尾调用符号（`auipc t1` + `jr t1` 一对，伪 op，终结 op），`tail foo`。
//!
//! 编码与共用实现见 `link.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Interners, Op, Operation, OperationState, Traits, ValueId};

use super::link::{Fields, Form, Kind};
use super::reg::AnyReg;
use super::symbol::{PcRel, Symbol};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// TAIL：尾调用符号
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tail {
    /// 尾调用的符号
    pub target: Symbol,
    /// 隐式读（返回值、调用参数，同 LLVM MIR 的 `implicit $x10`）；汇编不打印
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（物理寄存器：调用返回值、调用破坏的寄存器）；汇编不打印
    pub implicit_defs: Vec<AnyReg>,
}

const FORM: Form = Form { op: "riscv.tail", kind: Kind::Tail, rvc: &[] };

impl From<Fields> for Tail {
    fn from(f: Fields) -> Self {
        let PcRel::Symbol(target) = f.target else { return Self::default() };
        Self { target, implicit_uses: f.implicit_uses, implicit_defs: f.implicit_defs }
    }
}

impl Tail {
    fn fields(&self) -> Fields {
        Fields { target: PcRel::Symbol(self.target.clone()), implicit_uses: self.implicit_uses.clone(), implicit_defs: self.implicit_defs.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for Tail {
    const NAME: &str = "tail";
    const DIALECT: &str = "riscv";

    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR];

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Tail {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Tail {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Tail {
    const MNEMONICS: &'static [&'static str] = &["tail"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Tail {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Tail {
    const MATCH: &'static [(u64, u64)] = FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Tail {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::rejects_asm;
    use super::*;

    #[test]
    fn rejects() {
        rejects_asm::<Tail>(&["tail 16", "tail"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Tail {}
impl crate::MemAccess for Tail {}
