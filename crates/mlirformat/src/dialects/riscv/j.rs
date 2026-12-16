//! `riscv.j`：J：跳到块（`jal zero, L`），`j L`。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, Interners, Op, Operation, OperationState, Traits, ValueId};

use super::jump::{Fields, Form, Kind};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// J：无条件跳到块
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct J {
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
}

const FORM: Form = Form { op: "riscv.j", kind: Kind::J };

impl From<Fields> for J {
    fn from(f: Fields) -> Self {
        Self { dest: f.dest, dest_args: f.dest_args }
    }
}

impl J {
    fn fields(&self) -> Fields {
        Fields { dest: self.dest, dest_args: self.dest_args.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for J {
    const NAME: &str = "j";
    const DIALECT: &str = "riscv";

    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR];

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for J {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for J {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for J {
    const MNEMONICS: &'static [&'static str] = &["j"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for J {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for J {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for J {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for J {}
impl crate::MemAccess for J {}
