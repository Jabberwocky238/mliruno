//! `x86.jcxz`：JCXZ：cx 为 0 时跳转（16 位地址）。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, StaticSingleAssignment, ValueId};

use super::jump::{Form, JumpInsn, Kind};
#[allow(unused_imports)]
use super::reg::{Gpr, Size};
use super::sdm;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// JCXZ：cx 为 0 时跳转（16 位地址）
#[mlir::op(
    "x86.jcxz",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Jcxz {
    /// 读的计数寄存器
    #[dtype(reg = Gpr)]
    pub cnt: ValueId,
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
impl crate::IRParse<'_> for Jcxz {}

impl crate::IRPrint for Jcxz {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}

impl JumpInsn for Jcxz {
    const FORM: Form = Form { op: "x86.jcxz", kind: Kind::Jcxz(Size::W), short: true };

    fn flags(&self) -> ValueId {
        self.cnt
    }

    fn dest(&self) -> BlockId {
        self.dest
    }

    fn fall(&self) -> BlockId {
        self.fall
    }

    fn build(flags: ValueId, _cond: u8, dest: BlockId, fall: BlockId) -> Self {
        Self { cnt: flags, dest: dest, dest_args: Vec::new(), fall: fall, fall_args: Vec::new(), ..Self::default() }
    }
}

const TABLE: sdm::Table = mlir::x86_table!("x86.jcxz", "E3 cb N.E. a16 (D)");

impl MCPrint for Jcxz {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        sdm::write_mc(&TABLE, &self.jump_args(ssa)?, out)
    }
}

impl<'a> MCParse<'a> for Jcxz {
    const MATCH: &'static [(u64, u64)] = TABLE.patterns;

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let d = sdm::read_mc(&TABLE, p)?;
        Self::jump_from_sdm(d, ssa, p)
    }
}

impl<'a> AsmParse<'a> for Jcxz {
    const MNEMONICS: &'static [&'static str] = &["jcxz"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        Self::jump_asm_parse(ssa, p)
    }
}

impl AsmPrint for Jcxz {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        self.jump_asm_print(ssa, pr)
    }
}

