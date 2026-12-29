//! `aarch64.ldr`：LDR（偏移），取数，`ldr <Rt>, [<Xn|SP>{, #imm | , :lo12:sym}]`，不缩放时 `ldur`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{Checked, Encodable};
use super::ldst_imm::{Fields, Form, Access, Mode};
use super::reg::{DataKind, DataReg, FpSize};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// LDR（偏移）：取数
#[mlir::op(
    "aarch64.ldr",
    format = "$rn ` ` `[` `offset` `=` $offset `]` (`unscaled` $unscaled^)? attr-dict `:` type($rn) `->` type($rt)",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct Ldr {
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

const FORM: Form = Form { op: "aarch64.ldr", mnemonic: "ldr", unscaled: "ldur", store: false, variants: &[Access { size: 2, opc: 1, kind: DataKind::W }, Access { size: 3, opc: 1, kind: DataKind::X }, Access { size: 0, opc: 1, kind: DataKind::Fp(FpSize::B) }, Access { size: 1, opc: 1, kind: DataKind::Fp(FpSize::H) }, Access { size: 2, opc: 1, kind: DataKind::Fp(FpSize::S) }, Access { size: 3, opc: 1, kind: DataKind::Fp(FpSize::D) }, Access { size: 0, opc: 3, kind: DataKind::Fp(FpSize::Q) }], mode: Mode::Offset };

impl From<Fields> for Ldr {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, rn: f.rn, offset: f.offset, unscaled: f.unscaled, ..Self::default() }
    }
}

impl Ldr {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, rn: self.rn, offset: self.offset.clone(), unscaled: self.unscaled, ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<Ldr>;

impl Checked for Ldr {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for Ldr {
    const MNEMONICS: &'static [&'static str] = &["ldr", "ldur"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Ldr {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Ldr {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1), FORM.pattern(2), FORM.pattern(3), FORM.pattern(4), FORM.pattern(5), FORM.pattern(6), FORM.pattern(7), FORM.pattern(8), FORM.pattern(9), FORM.pattern(10), FORM.pattern(11), FORM.pattern(12), FORM.pattern(13)];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Ldr {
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
        check_asm_mc::<Ldr>(&[
            ("ldr x0, [x1]", 0xF940_0020),
            ("ldr x0, [x1, #8]", 0xF940_0420),
            ("ldr w2, [sp, #16380]", 0xB97F_FFE2),
            ("ldr x3, [x4, #32760]", 0xF97F_FC83),
            ("ldur x0, [x1, #-8]", 0xF85F_8020),
            ("ldur x0, [x1, #1]", 0xF840_1020),
            ("ldur x0, [x1, #8]", 0xF840_8020),
            ("ldr s0, [x1]", 0xBD40_0020),
            ("ldr d0, [x1, #8]", 0xFD40_0420),
            ("ldr q0, [sp, #16]", 0x3DC0_07E0),
            ("ldr b0, [x1, #1]", 0x3D40_0420),
            ("ldr h0, [x1, #2]", 0x7D40_0420),
            ("ldr q31, [x30, #65520]", 0x3DFF_FFDF),
            ("ldur d0, [x1, #-8]", 0xFC5F_8020),
            ("ldur q0, [x1, #1]", 0x3CC0_1020),
            ("ldur b3, [sp, #-256]", 0x3C50_03E3),
            ("ldur h3, [x2, #255]", 0x7C4F_F043),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ldr>(&["ldr x0, [x1, #-257]", "ldr x0, [w1]", "ldr x0, [x1, #8]!", "ldur x0, [x1, #256]", "ldur x0, [x1], #1", "ldur x0, [x1, :lo12:foo]", "ldr x0, [x1, :lo12:]", "ldr d0, [x1, #257]", "ldr q0, [x1, #65536]", "ldur q0, [x1, #256]"]);
    }
}
impl crate::MemAccess for Ldr {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
