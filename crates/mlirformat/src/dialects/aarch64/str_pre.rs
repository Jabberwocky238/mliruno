//! `aarch64.str_pre`：STR（前变址），存数，`str <Rt>, [<Xn|SP>, #imm]!`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{Checked, Encodable};
use super::ldst_imm::{Fields, Form, Access, Mode};
use super::reg::{DataKind, FpSize, Gpr};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// STR（前变址）：存数
#[mlir::op(
    "aarch64.str_pre",
    format = "$data `,` $rn ` ` `[` `kind` `=` $kind `,` `offset` `=` $offset `]` attr-dict `:` type($data) `,` type($rn) `->` type($wb)",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct StrPre {
    /// 存入的数据（读宽由本 op 定）
    #[dtype(reg = DataReg)]
    pub data: ValueId,
    /// 数据寄存器的种类与宽度
    pub kind: DataKind,
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 回写后的基址寄存器
    #[dtype]
    pub wb: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form { op: "aarch64.str_pre", mnemonic: "str", unscaled: "stur", store: true, variants: &[Access { size: 2, opc: 0, kind: DataKind::W }, Access { size: 3, opc: 0, kind: DataKind::X }, Access { size: 0, opc: 0, kind: DataKind::Fp(FpSize::B) }, Access { size: 1, opc: 0, kind: DataKind::Fp(FpSize::H) }, Access { size: 2, opc: 0, kind: DataKind::Fp(FpSize::S) }, Access { size: 3, opc: 0, kind: DataKind::Fp(FpSize::D) }, Access { size: 0, opc: 2, kind: DataKind::Fp(FpSize::Q) }], mode: Mode::Pre };

impl From<Fields> for StrPre {
    fn from(f: Fields) -> Self {
        Self { data: f.data, kind: f.kind, rn: f.rn, wb: f.wb, offset: f.offset.imm().unwrap_or(0), ..Self::default() }
    }
}

impl StrPre {
    fn fields(&self) -> Fields {
        Fields { data: self.data, kind: self.kind, rn: self.rn, wb: self.wb, offset: Lo12::Imm(self.offset), ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<StrPre>;

impl Checked for StrPre {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for StrPre {
    const MNEMONICS: &'static [&'static str] = &["str"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for StrPre {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for StrPre {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1), FORM.pattern(2), FORM.pattern(3), FORM.pattern(4), FORM.pattern(5), FORM.pattern(6)];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for StrPre {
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
        check_asm_mc::<StrPre>(&[
            ("str x2, [sp, #-16]!", 0xF81F_0FE2),
            ("str d0, [sp, #-16]!", 0xFC1F_0FE0),
            ("str h2, [x3, #-2]!", 0x7C1F_EC62),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<StrPre>(&["str x1, [x1, #8]!", "str d0, [w1]", "str q0, [x1, #256]!"]);
    }
}
impl crate::MemAccess for StrPre {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
