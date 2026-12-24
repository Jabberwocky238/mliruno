//! `aarch64.stp`：成对存数（偏移），`stp <Rt>, <Rt2>, [<Xn|SP>{, #imm}]`。
//!
//! 编码与共用实现见 `ldst_pair.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::common::{Checked, Encodable};
use super::ldst_imm::Variant;
use super::ldst_pair::{PairMode, Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, MCParse, MCPrint, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// STP（偏移）
#[mlir::op(
    "aarch64.stp",
    format = "$rt `,` $rt2 `,` $rn ` ` `[` `offset` `=` $offset `]` (`wide` $wide^)? attr-dict `:` type($rt) `,` type($rt2) `,` type($rn) `->` `(` `)`",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct Stp {
    /// 第一个存入的数据 Rt（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rt: ValueId,
    /// 第二个存入的数据 Rt2（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rt2: ValueId,
    /// 数据为 X（否则 W）
    pub wide: bool,
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form {
    op: "aarch64.stp",
    mnemonic: "stp",
    store: true,
    variants: &[Variant { size: 2, opc: 0, wide: false }, Variant { size: 3, opc: 2, wide: true }],
    mode: PairMode::Offset,
};

impl From<Fields> for Stp {
    fn from(f: Fields) -> Self {
        Self {
            rt: f.data,
            rt2: f.data2,
            wide: f.wide,
            rn: f.rn,
            offset: f.offset,
            ..Self::default()
        }
    }
}

impl Stp {
    fn fields(&self) -> Fields {
        Fields {
            data: self.rt,
            data2: self.rt2,
            wide: self.wide,
            rn: self.rn,
            offset: self.offset,
            ..Fields::default()
        }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<Stp>;

impl Checked for Stp {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for Stp {
    const MNEMONICS: &'static [&'static str] = &["stp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Stp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Stp {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Stp {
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
        check_asm_mc::<Stp>(&[("stp w5, w6, [x7, #252]", 0x291F_98E5), ("stp x0, x1, [x2, #504]", 0xA91F_8440), ("stp x0, x0, [x1]", 0xA900_0020)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Stp>(&["stp x0, x1, [x2, #4]", "stp x0, w1, [x2]"]);
    }
}
impl crate::MemAccess for Stp {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
