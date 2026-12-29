//! `riscv.tail`：TAIL：尾调用符号（`auipc t1` + `jr t1` 一对，伪 op，终结 op），`tail foo`。
//!
//! 编码与共用实现见 `link.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::link::{Fields, Form, Kind};
use super::symbol::{PcRel, Symbol};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// TAIL：尾调用符号
#[mlir::op(
    "riscv.tail",
    format = "$target (`implicit` `(` $implicit_uses^ `)`)? attr-dict `:` (type($implicit_uses)^)? `->` `(` `)`",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Tail {
    /// 尾调用的符号
    pub target: Symbol,
    /// 隐式读（返回值、调用参数，同 LLVM MIR 的 `implicit $x10`）；汇编不打印
    pub implicit_uses: Vec<ValueId>,
}

const FORM: Form = Form { op: "riscv.tail", kind: Kind::Tail };

impl From<Fields> for Tail {
    fn from(f: Fields) -> Self {
        let PcRel::Symbol(target) = f.target else { return Self::default() };
        Self { target, implicit_uses: f.implicit_uses, ..Self::default() }
    }
}

impl Tail {
    fn fields(&self) -> Fields {
        Fields { target: PcRel::Symbol(self.target.clone()), implicit_uses: self.implicit_uses.clone(), ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for Tail {
    const MNEMONICS: &'static [&'static str] = &["tail"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Tail {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Tail {
    const MATCH: &'static [(u64, u64)] = FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Tail {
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
        rejects_asm::<Tail>(&["tail 16", "tail"]);
    }
}