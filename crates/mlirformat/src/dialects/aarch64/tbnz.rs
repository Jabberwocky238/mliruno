//! `aarch64.tbnz`：TBNZ，`tbnz <R><t>, #<bit>, <label>`。
//!
//! 编码与共用实现见 `branch.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, Interners, Op, Operation, StaticSingleAssignment, Traits, ValueId};

use super::branch::{Fields, Form, Kind};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, McCursor, McOut, MCParse, MCPrint, ParseError, Printer, PrintError};

/// TBNZ
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tbnz {
    /// 测试的寄存器
    pub rt: ValueId,
    /// 测试的位（0..64；≥ 32 时按 x 寄存器）
    pub bit: u8,
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
    /// 落空目标（布局上的下一块）
    pub fall: BlockId,
    /// 落空目标的块参数
    pub fall_args: Vec<ValueId>,
}

const FORM: Form = Form { op: "aarch64.tbnz", kind: Kind::Tbz(true) };

impl From<Fields> for Tbnz {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, bit: f.bit, dest: f.dest, dest_args: f.dest_args, fall: f.fall, fall_args: f.fall_args }
    }
}

impl Tbnz {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, bit: self.bit, dest: self.dest, dest_args: self.dest_args.clone(), fall: self.fall, fall_args: self.fall_args.clone(), ..Fields::default() }
    }
}

impl Op for Tbnz {
    const NAME: &str = "tbnz";
    const DIALECT: &str = "aarch64";

    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR, Traits::NO_MEMORY_EFFECT];

    fn to_op(&self, itn: &Interners) -> Operation {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation, itn: &Interners) -> Option<Self> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Tbnz {
    fn ir_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Tbnz {
    fn ir_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Tbnz {
    const MNEMONICS: &'static [&'static str] = &["tbnz"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Tbnz {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Tbnz {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Tbnz {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Tbnz {}
impl crate::MemAccess for Tbnz {}
