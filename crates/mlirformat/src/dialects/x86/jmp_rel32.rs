//! `x86.jmp_rel32`：JMP（4 字节位移）：跳到块，`jmp L`。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, StaticSingleAssignment, ValueId};

use super::jump::{Form, JumpInsn, Kind};
use super::sdm;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// JMP：无条件跳到块（rel32）
#[mlir::op(
    "x86.jmp_rel32",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct JmpRel32 {
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
}

// 没有 custom 形式
impl crate::IRParse<'_> for JmpRel32 {}

impl crate::IRPrint for JmpRel32 {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}

impl JumpInsn for JmpRel32 {
    const FORM: Form = Form { op: "x86.jmp_rel32", kind: Kind::Jmp, short: false };

    fn dest(&self) -> BlockId {
        self.dest
    }

    fn build(_flags: ValueId, _cond: u8, dest: BlockId, _fall: BlockId) -> Self {
        Self { dest: dest, dest_args: Vec::new(), ..Self::default() }
    }
}

const TABLE: sdm::Table = mlir::x86_table!("x86.jmp_rel32", "E9 cd (D)");

impl MCPrint for JmpRel32 {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        sdm::write_mc(&TABLE, &self.jump_args(ssa)?, out)
    }
}

impl<'a> MCParse<'a> for JmpRel32 {
    const MATCH: &'static [(u64, u64)] = TABLE.patterns;

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let d = sdm::read_mc(&TABLE, p)?;
        Self::jump_from_sdm(d, ssa, p)
    }
}

impl<'a> AsmParse<'a> for JmpRel32 {
    const MNEMONICS: &'static [&'static str] = &["jmp"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        Self::jump_asm_parse(ssa, p)
    }
}

impl AsmPrint for JmpRel32 {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        self.jump_asm_print(ssa, pr)
    }
}

