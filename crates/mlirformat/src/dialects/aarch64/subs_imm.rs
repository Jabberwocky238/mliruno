//! `aarch64.subs_imm`：SUBS (immediate)，`subs <Xd>, <Xn|SP>, #imm{, lsl #12}`；别名 `cmp <Xn|SP>, #imm`（Rd 为零寄存器）。
//!
//! 编码与共用实现见 `addsub_imm.rs`（sf 1 1 100010 sh imm12 Rn Rd）。结果多一个条件标志 `!aarch64.nzcv`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::addsub_imm::{Fields, Form};
use super::reg::{Gpr, Nzcv};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::Imm12Range;

/// SUBS (immediate)
#[mlir::op(
    "aarch64.subs_imm",
    format = "$rn `,` $imm12 (`,` `lsl` `12` $lsl12^)? attr-dict `:` type($rn) `->` type($rd) `,` type($nzcv)",
    traits(NoMemoryEffect, Imm12Range(imm12)),
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct SubsImm {
    /// 操作数 Rn（编号 31 为 SP），寄存器在它的类型上
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
    /// 条件标志结果
    #[dtype]
    pub nzcv: Nzcv,
    /// 12 位无符号立即数
    pub imm12: u16,
    /// 立即数左移 12 位
    pub lsl12: bool,
}

const FORM: Form = Form {
    op: "aarch64.subs_imm",
    mnemonic: "subs",
    sub: true,
    flags: true,
};

impl From<Fields> for SubsImm {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rd: f.rd,
            imm12: f.imm.imm().unwrap_or(0) as u16,
            lsl12: f.lsl12,
            ..Self::default()
        }
    }
}

impl SubsImm {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rd: self.rd,
            imm: Lo12::Imm(self.imm12.into()),
            lsl12: self.lsl12,
        }
    }
}

impl<'a> AsmParse<'a> for SubsImm {
    const MNEMONICS: &'static [&'static str] = &["subs", "cmp"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for SubsImm {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for SubsImm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for SubsImm {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<SubsImm>(&[
            ("subs x0, x1, #16", 0xF100_4020),
            ("cmp x3, #5", 0xF100_147F),
            ("cmp sp, #1, lsl #12", 0xF140_07FF),
            ("subs w9, w10, #0", 0x7100_0149),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SubsImm>(&["subs sp, x1, #1", "cmp x0, #5000", "cmn x0, #1"]);
    }
}