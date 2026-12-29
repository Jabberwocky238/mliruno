//! `x86.jcc_rel32`：J<cc>（4 字节位移）：条件跳转，条件为属性 `cond`。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, StaticSingleAssignment, ValueId};

use super::jump::{Form, JCC_MNEMONICS, JumpInsn, Kind};
#[allow(unused_imports)]
use super::reg::Eflags;
use super::sdm;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// J<cc>：条件跳转（rel32）
#[mlir::op(
    "x86.jcc_rel32",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct JccRel32 {
    /// 读的条件标志
    #[dtype(reg = Eflags)]
    pub flags: ValueId,
    /// 条件码（0..16：o no b ae e ne be a s ns p np l ge le g）
    #[attr]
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

// 没有 custom 形式
impl crate::IRParse<'_> for JccRel32 {}

impl crate::IRPrint for JccRel32 {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}

impl JumpInsn for JccRel32 {
    const FORM: Form = Form { op: "x86.jcc_rel32", kind: Kind::Jcc, short: false };

    fn flags(&self) -> ValueId {
        self.flags
    }

    fn cond(&self) -> u8 {
        self.cond
    }

    fn dest(&self) -> BlockId {
        self.dest
    }

    fn fall(&self) -> BlockId {
        self.fall
    }

    fn build(flags: ValueId, cond: u8, dest: BlockId, fall: BlockId) -> Self {
        Self { flags: flags, cond: cond, dest: dest, dest_args: Vec::new(), fall: fall, fall_args: Vec::new(), ..Self::default() }
    }
}

const TABLE: sdm::Table = mlir::x86_table!("x86.jcc_rel32", "0F 80+cc cd (D)");

impl MCPrint for JccRel32 {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        sdm::write_mc(&TABLE, &self.jump_args(ssa)?, out)
    }
}

impl<'a> MCParse<'a> for JccRel32 {
    const MATCH: &'static [(u64, u64)] = TABLE.patterns;

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let d = sdm::read_mc(&TABLE, p)?;
        Self::jump_from_sdm(d, ssa, p)
    }
}

impl<'a> AsmParse<'a> for JccRel32 {
    const MNEMONICS: &'static [&'static str] = JCC_MNEMONICS;

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        Self::jump_asm_parse(ssa, p)
    }
}

impl AsmPrint for JccRel32 {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        self.jump_asm_print(ssa, pr)
    }
}

