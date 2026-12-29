//! `aarch64.ldp_w_pre`：成对取 W 寄存器（前变址），`ldp <Wt>, <Wt2>, [<Xn|SP>, #imm]!`。汇编见 `ldst_pair.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::ldst_pair::{Form, PairMode};
use super::reg::{GprW, GprXSp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, PairOff, ParseError, PrintError};

/// LDP：成对取 W 寄存器（前变址）
#[mlir::op(
    "aarch64.ldp_w_pre",
    format = "$rn ` ` `[` `offset` `=` $offset `]` attr-dict `:` type($rn) `->` type($rt) `,` type($rt2) `,` type($wb)",
    mcfmt = "00 101 0 011 1 offset:7 rt2:5 {wb,rn}:5 rt:5",
    traits(CustomMemAccess),
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct LdpWPre {
    /// 基址 Rn（编号 31 为 SP；与回写的 `wb` 同一个寄存器）
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 第一个取到的（低地址）
    #[dtype]
    pub rt: GprW,
    /// 第二个取到的（高地址）
    #[dtype]
    pub rt2: GprW,
    /// 回写后的基址
    #[dtype]
    pub wb: GprXSp,
    /// 字节偏移（4 的倍数，-256..=252）
    pub offset: PairOff<4>,
}

const FORM: Form = Form { mnemonic: "ldp", mode: PairMode::Pre };

impl<'a> AsmParse<'a> for LdpWPre {
    const MNEMONICS: &'static [&'static str] = &["ldp"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.parse_load(ssa, p).map(|(rn, offset, rt, rt2, wb)| Self { rn, offset, rt, rt2, wb, ..Self::default() })
    }
}

impl AsmPrint for LdpWPre {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.print_load(ssa, self.rt, self.rt2, self.rn, self.offset.0)
    }
}

impl crate::MemAccess for LdpWPre {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.offset.0, ..crate::Access::read(self.rn, crate::AccessSize::Fixed(Some(8))) }])
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<LdpWPre>(&[("ldp w0, w1, [x2, #8]!", 0x29C1_0440)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdpWPre>(&["ldp w0, w1, [x2, #256]!", "ldp w0, x1, [x2, #8]!", "ldp w0, w0, [x1, #8]!", "ldp w0, w1, [x0, #16]!"]);
    }
}
