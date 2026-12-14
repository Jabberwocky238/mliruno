//! `riscv.c_bcond`：压缩的条件跳转 `c.beqz` / `c.bnez`（16 位，±256B，与 0 比较；方言须开 C 扩展），条件为属性 `cond`。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, Op, Operation, OperationState, Traits, ValueId};

use super::jump::{Fields, Form, Kind};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// 压缩的条件跳转
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CBcond {
    /// 与 0 比较的 rs1（须为 x8..x15）
    pub rs1: ValueId,
    /// 条件：0 eq（`c.beqz`），1 ne（`c.bnez`）
    pub cond: u8,
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
    /// 落空目标（布局上的下一块）
    pub fall: BlockId,
    /// 落空目标的块参数
    pub fall_args: Vec<ValueId>,
}

const FORM: Form = Form { op: "riscv.c_bcond", kind: Kind::CBcond };

impl From<Fields> for CBcond {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, cond: f.cond, dest: f.dest, dest_args: f.dest_args, fall: f.fall, fall_args: f.fall_args }
    }
}

impl CBcond {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, cond: self.cond, dest: self.dest, dest_args: self.dest_args.clone(), fall: self.fall, fall_args: self.fall_args.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for CBcond {
    const NAME: &str = "c_bcond";
    const DIALECT: &str = "riscv";

    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR];

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for CBcond {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for CBcond {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for CBcond {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for CBcond {
    const MNEMONICS: &'static [&'static str] = &["c.beqz", "c.bnez"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CBcond {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for CBcond {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CBcond {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for CBcond {}
impl crate::MemAccess for CBcond {}
