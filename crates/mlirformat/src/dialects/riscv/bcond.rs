//! `riscv.bcond`：条件跳转 `beq` / `bne` / `blt` / `bge` / `bltu` / `bgeu`，条件为属性 `cond`。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, Op, Operation, OperationState, Traits, ValueId};

use super::jump::{Fields, Form, BCOND_MNEMONICS, Kind};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// 条件跳转
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bcond {
    /// 比较的 rs1
    pub rs1: ValueId,
    /// 比较的 rs2
    pub rs2: ValueId,
    /// 条件（funct3）：0 eq，1 ne，4 lt，5 ge，6 ltu，7 geu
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

const FORM: Form = Form { op: "riscv.bcond", kind: Kind::Bcond };

impl From<Fields> for Bcond {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rs2: f.rs2, cond: f.cond, dest: f.dest, dest_args: f.dest_args, fall: f.fall, fall_args: f.fall_args }
    }
}

impl Bcond {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rs2: self.rs2, cond: self.cond, dest: self.dest, dest_args: self.dest_args.clone(), fall: self.fall, fall_args: self.fall_args.clone() }
    }
}

impl<'a> Op<'a> for Bcond {
    const NAME: &str = "bcond";
    const DIALECT: &str = "riscv";

    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR];

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Bcond {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Bcond {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Bcond {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Bcond {
    const MNEMONICS: &'static [&'static str] = BCOND_MNEMONICS;

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Bcond {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Bcond {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Bcond {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Bcond {}
impl crate::MemAccess for Bcond {}
