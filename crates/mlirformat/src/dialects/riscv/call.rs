//! `riscv.call`：CALL：调用符号（`auipc ra` + `jalr ra` 一对，伪 op），`call foo`。
//!
//! 编码与共用实现见 `link.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::link::{Fields, Form, Kind};
use super::reg::{AnyReg, Gpr, Ra};
use super::symbol::{PcRel, Symbol};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// CALL：调用符号
#[mlir::op(
    "riscv.call",
    format = "$target (`implicit` `(` $implicit_uses^ `)`)? attr-dict `:` (type($implicit_uses)^)? `->` type($ra) (`,` type($implicit_defs)^)?",
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct Call {
    /// 被调用的符号
    pub target: Symbol,
    /// 隐式读（返回值、调用参数，同 LLVM MIR 的 `implicit $x10`）；汇编不打印
    pub implicit_uses: Vec<ValueId>,
    /// 返回地址：固定写 ra
    #[dtype]
    pub ra: Ra,
    /// 隐式写（物理寄存器：调用返回值、调用破坏的寄存器）；汇编不打印
    #[dtype]
    pub implicit_defs: Vec<AnyReg>,
}

const FORM: Form = Form { op: "riscv.call", kind: Kind::Call };

impl From<Fields> for Call {
    fn from(f: Fields) -> Self {
        let PcRel::Symbol(target) = f.target else { return Self::default() };
        Self { target, implicit_uses: f.implicit_uses, implicit_defs: f.implicit_defs, ..Self::default() }
    }
}

impl Call {
    fn fields(&self) -> Fields {
        Fields { rd: Gpr::RA, target: PcRel::Symbol(self.target.clone()), implicit_uses: self.implicit_uses.clone(), implicit_defs: self.implicit_defs.clone(), ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for Call {
    const MNEMONICS: &'static [&'static str] = &["call"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Call {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Call {
    const MATCH: &'static [(u64, u64)] = FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Call {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::rejects_asm;
    use super::*;

    #[test]
    fn rejects() {
        rejects_asm::<Call>(&["call 16"]);
    }
}