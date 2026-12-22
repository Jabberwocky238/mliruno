//! `aarch64.ldrb_pre`：LDRB（前变址），取字节（零扩展），`ldrb <Rt>, [<Xn|SP>, #imm]!`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::common::{Checked, Encodable};
use super::ldst_imm::{Fields, Form, Access, Mode};
use super::reg::{DataKind, DataReg, Gpr};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// LDRB（前变址）：取字节（零扩展）
#[mlir::op(
    "aarch64.ldrb_pre",
    format = "$rn ` ` `[` `offset` `=` $offset `]` attr-dict `:` type($rn) `->` type($rt) `,` type($wb)",
    traits(CustomMemAccess, Fits()),
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct LdrbPre {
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

const FORM: Form = Form { op: "aarch64.ldrb_pre", mnemonic: "ldrb", unscaled: "ldurb", store: false, variants: &[Access { size: 0, opc: 1, kind: DataKind::W }], mode: Mode::Pre };

impl From<Fields> for LdrbPre {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, rn: f.rn, wb: f.wb, offset: f.offset.imm().unwrap_or(0), ..Self::default() }
    }
}

impl LdrbPre {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, rn: self.rn, wb: self.wb, offset: Lo12::Imm(self.offset), ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<LdrbPre>;

impl Checked for LdrbPre {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for LdrbPre {
    const MNEMONICS: &'static [&'static str] = &["ldrb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdrbPre {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for LdrbPre {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdrbPre {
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
        check_asm_mc::<LdrbPre>(&[
            ("ldrb w5, [x6, #255]!", 0x384F_FCC5),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdrbPre>(&["ldrb w0, [x1, #256]!", "ldrb w0, [x1, #1]", "ldrb w1, [x1, #8]!", "ldrb x0, [x1, #1]!"]);
    }
}
impl crate::MemAccess for LdrbPre {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
