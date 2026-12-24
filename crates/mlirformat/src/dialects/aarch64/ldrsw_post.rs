//! `aarch64.ldrsw_post`：LDRSW（后变址），取字（符号扩展到 64 位），`ldrsw <Rt>, [<Xn|SP>], #imm`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::common::{Checked, Encodable};
use super::ldst_imm::{Fields, Form, Access, Mode};
use super::reg::{DataKind, DataReg, Gpr};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// LDRSW（后变址）：取字（符号扩展到 64 位）
#[mlir::op(
    "aarch64.ldrsw_post",
    format = "$rn ` ` `[` `offset` `=` $offset `]` attr-dict `:` type($rn) `->` type($rt) `,` type($wb)",
    traits(CustomMemAccess, Fits()),
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct LdrswPost {
    /// 取到的 Rt（通用寄存器编号 31 为零寄存器）
    #[dtype]
    pub rt: DataReg,
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 回写后的基址寄存器
    #[dtype]
    pub wb: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form { op: "aarch64.ldrsw_post", mnemonic: "ldrsw", unscaled: "ldursw", store: false, variants: &[Access { size: 2, opc: 2, kind: DataKind::X }], mode: Mode::Post };

impl From<Fields> for LdrswPost {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, rn: f.rn, wb: f.wb, offset: f.offset.imm().unwrap_or(0), ..Self::default() }
    }
}

impl LdrswPost {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, rn: self.rn, wb: self.wb, offset: Lo12::Imm(self.offset), ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<LdrswPost>;

impl Checked for LdrswPost {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for LdrswPost {
    const MNEMONICS: &'static [&'static str] = &["ldrsw"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdrswPost {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for LdrswPost {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdrswPost {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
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
        check_asm_mc::<LdrswPost>(&[
            ("ldrsw x7, [x8], #4", 0xB880_4507),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdrswPost>(&["ldrsw x0, [x1], #-257", "ldrsw x0, [x1, #1]", "ldrsw x1, [x1], #8"]);
    }
}
impl crate::MemAccess for LdrswPost {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
