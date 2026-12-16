//! `x86.jmp_rel32`：JMP（4 字节位移）：跳到块，`jmp L`。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, ValueId};

use super::jump::{Form, JumpInsn, Kind};
use super::sdm::{Args, Decoded, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// JMP：无条件跳到块（rel32）
#[mlir::op(
    "x86.jmp_rel32",
    generic_only,
    mcfmt = "E9 cd",
    op_en = "D",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct JmpRel32 {
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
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

impl<'a> SdmOp<'a> for JmpRel32 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        self.jump_args(ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        Self::jump_from_sdm(d, ssa, p)
    }
}

impl<'a> AsmParse<'a> for JmpRel32 {
    const MNEMONICS: &'static [&'static str] = &["jmp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        Self::jump_asm_parse(ssa, p)
    }
}

impl AsmPrint for JmpRel32 {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        self.jump_asm_print(ssa, pr)
    }
}

