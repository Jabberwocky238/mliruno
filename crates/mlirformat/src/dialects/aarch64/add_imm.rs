//! `aarch64.add_imm`：ADD (immediate)，`add <Xd|SP>, <Xn|SP>, #imm{, lsl #12}`；别名 `mov <Xd|SP>, <Xn|SP>`。
//!
//! 编码与共用实现见 `addsub_imm.rs`（sf 0 0 100010 sh imm12 Rn Rd）。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::addsub_imm::{Fields, Form};
use super::reg::Gpr;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::AddImmRange;

/// ADD (immediate)
#[mlir::op(
    "aarch64.add_imm",
    format = "$rn `,` $imm (`,` `lsl` `12` $lsl12^)? attr-dict `:` type($rn) `->` type($rd)",
    traits(NoMemoryEffect, AddImmRange(imm, lsl12))
)]
#[derive(PartialEq)]
pub struct AddImm {
    /// 操作数 Rn（编号 31 为 SP），寄存器在它的类型上
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为 SP）
    #[dtype]
    pub rd: Gpr,
    /// 12 位无符号立即数，或 `:lo12:` 符号（编码填 0，登记 fixup `add_lo12`）
    pub imm: Lo12,
    /// 立即数左移 12 位
    pub lsl12: bool,
}

const FORM: Form = Form {
    op: "aarch64.add_imm",
    mnemonic: "add",
    sub: false,
    flags: false,
};

impl From<Fields> for AddImm {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rd: f.rd,
            imm: f.imm,
            lsl12: f.lsl12,
            ..Self::default()
        }
    }
}

impl AddImm {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rd: self.rd,
            imm: self.imm.clone(),
            lsl12: self.lsl12,
        }
    }
}

impl<'a> AsmParse<'a> for AddImm {
    const MNEMONICS: &'static [&'static str] = &["add", "mov"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for AddImm {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for AddImm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for AddImm {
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
        check_asm_mc::<AddImm>(&[
            ("add x0, x1, #16", 0x9100_4020),
            ("add w3, wsp, #4095, lsl #12", 0x117F_FFE3),
            ("mov sp, x9", 0x9100_013F),
            ("add x30, x29, #0", 0x9100_03BE),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AddImm>(&["add x0, w1, #1", "add x0, x1, #4096", "add x0, xzr, #1", "mov x0, x1", "sub x0, x1, #1", "add x0, x1, #1, lsl #3", "add x0, x1, :lo12:foo, lsl #12", "add x0, x1, :lo12:"]);
    }
}