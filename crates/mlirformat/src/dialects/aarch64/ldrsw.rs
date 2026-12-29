//! `aarch64.ldrsw`：LDRSW（偏移），取字（符号扩展到 64 位），`ldrsw <Rt>, [<Xn|SP>{, #imm | , :lo12:sym}]`，不缩放时 `ldursw`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::ldst_imm::{Fields, Form, Access, Mode};
use super::reg::{DataKind, DataReg};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::{Checked, Encodable};

/// LDRSW（偏移）：取字（符号扩展到 64 位）
#[mlir::op(
    "aarch64.ldrsw",
    format = "$rn ` ` `[` `offset` `=` $offset `]` (`unscaled` $unscaled^)? attr-dict `:` type($rn) `->` type($rt)",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct Ldrsw {
    /// 取到的 Rt（通用寄存器编号 31 为零寄存器）
    #[dtype]
    pub rt: DataReg,
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 字节偏移，或 `:lo12:` 符号
    pub offset: Lo12,
    /// 偏移也能缩放时强制用不缩放编码（`ldur` 一类）
    pub unscaled: bool,
}

const FORM: Form = Form { op: "aarch64.ldrsw", mnemonic: "ldrsw", unscaled: "ldursw", store: false, variants: &[Access { size: 2, opc: 2, kind: DataKind::X }], mode: Mode::Offset };

impl From<Fields> for Ldrsw {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, rn: f.rn, offset: f.offset, unscaled: f.unscaled, ..Self::default() }
    }
}

impl Ldrsw {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, rn: self.rn, offset: self.offset.clone(), unscaled: self.unscaled, ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<Ldrsw>;

impl Checked for Ldrsw {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for Ldrsw {
    const MNEMONICS: &'static [&'static str] = &["ldrsw", "ldursw"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Ldrsw {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Ldrsw {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1)];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Ldrsw {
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
        check_asm_mc::<Ldrsw>(&[
            ("ldrsw x24, [x25, #16380]", 0xB9BF_FF38),
            ("ldursw x10, [x11, #-4]", 0xB89F_C16A),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ldrsw>(&["ldrsw x0, [x1, #-257]", "ldrsw x0, [w1]", "ldrsw x0, [x1, #8]!", "ldursw x0, [x1, #256]", "ldursw x0, [x1], #1", "ldursw x0, [x1, :lo12:foo]", "ldrsw x0, [x1, :lo12:]"]);
    }
}
impl crate::MemAccess for Ldrsw {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
