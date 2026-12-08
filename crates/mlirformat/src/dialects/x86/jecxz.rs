//! `x86.jecxz`：JECXZ：ecx 为 0 时跳转（32 位地址）。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, ValueId};

use super::jump::{Fields, Form, Kind};
#[allow(unused_imports)]
use super::reg::{Gpr, Size};
use super::sdm::{Args, Decoded, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// JECXZ：ecx 为 0 时跳转（32 位地址）
#[mlir::op(
    "x86.jecxz",
    generic_only,
    mcfmt = "67 E3 cb",
    op_en = "D",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Jecxz {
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

const FORM: Form = Form { op: "x86.jecxz", kind: Kind::Jcxz(Size::D), short: true };

impl From<Fields> for Jecxz {
    fn from(f: Fields) -> Self {
        Self { cnt: f.flags, dest: f.dest, dest_args: f.dest_args, fall: f.fall, fall_args: f.fall_args, ..Self::default() }
    }
}

impl Jecxz {
    fn fields(&self) -> Fields {
        Fields { flags: self.cnt, dest: self.dest, dest_args: self.dest_args.clone(), fall: self.fall, fall_args: self.fall_args.clone(), ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for Jecxz {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for Jecxz {
    const MNEMONICS: &'static [&'static str] = &["jecxz"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Jecxz {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, pr)
    }
}

