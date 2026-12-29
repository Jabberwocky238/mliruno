//! `aarch64.str`：STR（偏移），存数，`str <Rt>, [<Xn|SP>{, #imm | , :lo12:sym}]`，不缩放时 `stur`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{Checked, Encodable};
use super::ldst_imm::{Fields, Form, Access, Mode};
use super::reg::{DataKind, FpSize};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// STR（偏移）：存数
#[mlir::op(
    "aarch64.str",
    format = "$data `,` $rn ` ` `[` `kind` `=` $kind `,` `offset` `=` $offset `]` (`unscaled` $unscaled^)? attr-dict `:` type($data) `,` type($rn) `->` `(` `)`",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct Str {
    /// 存入的数据（读宽由本 op 定）
    #[dtype(reg = DataReg)]
    pub data: ValueId,
    /// 数据寄存器的种类与宽度
    pub kind: DataKind,
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 字节偏移，或 `:lo12:` 符号
    pub offset: Lo12,
    /// 偏移也能缩放时强制用不缩放编码（`ldur` 一类）
    pub unscaled: bool,
}

const FORM: Form = Form { op: "aarch64.str", mnemonic: "str", unscaled: "stur", store: true, variants: &[Access { size: 2, opc: 0, kind: DataKind::W }, Access { size: 3, opc: 0, kind: DataKind::X }, Access { size: 0, opc: 0, kind: DataKind::Fp(FpSize::B) }, Access { size: 1, opc: 0, kind: DataKind::Fp(FpSize::H) }, Access { size: 2, opc: 0, kind: DataKind::Fp(FpSize::S) }, Access { size: 3, opc: 0, kind: DataKind::Fp(FpSize::D) }, Access { size: 0, opc: 2, kind: DataKind::Fp(FpSize::Q) }], mode: Mode::Offset };

impl From<Fields> for Str {
    fn from(f: Fields) -> Self {
        Self { data: f.data, kind: f.kind, rn: f.rn, offset: f.offset, unscaled: f.unscaled, ..Self::default() }
    }
}

impl Str {
    fn fields(&self) -> Fields {
        Fields { data: self.data, kind: self.kind, rn: self.rn, offset: self.offset.clone(), unscaled: self.unscaled, ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<Str>;

impl Checked for Str {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for Str {
    const MNEMONICS: &'static [&'static str] = &["str", "stur"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Str {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Str {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1), FORM.pattern(2), FORM.pattern(3), FORM.pattern(4), FORM.pattern(5), FORM.pattern(6), FORM.pattern(7), FORM.pattern(8), FORM.pattern(9), FORM.pattern(10), FORM.pattern(11), FORM.pattern(12), FORM.pattern(13)];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Str {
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
        check_asm_mc::<Str>(&[
            ("str x5, [sp, #8]", 0xF900_07E5),
            ("str w6, [x7]", 0xB900_00E6),
            ("stur w2, [x3, #-256]", 0xB810_0062),
            ("str s0, [x1, #4]", 0xBD00_0420),
            ("str d31, [sp, #32760]", 0xFD3F_FFFF),
            ("str q1, [x2, #65520]", 0x3DBF_FC41),
            ("str b0, [x1]", 0x3D00_0020),
            ("str h0, [x1, #4094]", 0x7D1F_FC20),
            ("stur s0, [x1, #-256]", 0xBC10_0020),
            ("stur b0, [x1, #255]", 0x3C0F_F020),
            ("stur q0, [x1, #-1]", 0x3C9F_F020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Str>(&["str x0, [x1, #-257]", "str x0, [w1]", "str x0, [x1, #8]!", "stur x0, [x1, #256]", "stur x0, [x1], #1", "stur x0, [x1, :lo12:foo]", "str x0, [x1, :lo12:]", "str d0, [x1, #257]", "str q0, [x1, #65536]", "stur q0, [x1, #256]"]);
    }
}
impl crate::MemAccess for Str {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
