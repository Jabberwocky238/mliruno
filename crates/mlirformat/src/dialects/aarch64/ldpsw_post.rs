//! `aarch64.ldpsw_post`：成对取字并符号扩展（后变址），`ldpsw <Rt>, <Rt2>, [<Xn|SP>], #imm`。
//!
//! 编码与共用实现见 `ldst_pair.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::common::{Checked, Encodable};
use super::ldst_imm::Variant;
use super::ldst_pair::{PairMode, Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, MCParse, MCPrint, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// LDPSW（后变址）
#[mlir::op(
    "aarch64.ldpsw_post",
    format = "$rn ` ` `[` `offset` `=` $offset `]` attr-dict `:` type($rn) `->` type($rt) `,` type($rt2) `,` type($wb)",
    traits(CustomMemAccess, Fits()),
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct LdpswPost {
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 第一个取到的 Rt 的寄存器
    #[dtype]
    pub rt: Gpr,
    /// 第二个取到的 Rt2 的寄存器
    #[dtype]
    pub rt2: Gpr,
    /// 回写后基址的寄存器（与 Rn 同一寄存器）
    #[dtype]
    pub wb: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form {
    op: "aarch64.ldpsw_post",
    mnemonic: "ldpsw",
    store: false,
    variants: &[Variant { size: 2, opc: 1, wide: true }],
    mode: PairMode::Post,
};

impl From<Fields> for LdpswPost {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rt: f.rt,
            rt2: f.rt2,
            wb: f.wb,
            offset: f.offset,
            ..Self::default()
        }
    }
}

impl LdpswPost {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rt: self.rt,
            rt2: self.rt2,
            wb: self.wb,
            offset: self.offset,
            ..Fields::default()
        }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<LdpswPost>;

impl Checked for LdpswPost {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for LdpswPost {
    const MNEMONICS: &'static [&'static str] = &["ldpsw"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdpswPost {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for LdpswPost {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdpswPost {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<LdpswPost>(&[("ldpsw x8, x9, [x10], #-256", 0x68E0_2548)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdpswPost>(&[
            "ldpsw x0, x1, [x2], #-1032",
            "ldpsw x0, w1, [x2], #8",
            "ldpsw x0, x0, [x1], #8",
            "ldpsw x0, x1, [x0], #16",
            "ldpsw w0, w1, [x2], #8",
        ]);
    }
}
impl crate::MemAccess for LdpswPost {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
