//! `aarch64.stp_w_post`：成对存 W 寄存器（后变址），`stp <Wt>, <Wt2>, [<Xn|SP>], #imm`。汇编见 `ldst_pair.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::ldst_pair::{Form, PairMode};
use super::reg::{GprW, GprXSp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, PairOff, ParseError, PrintError};

/// STP：成对存 W 寄存器（后变址）
#[mlir::op(
    "aarch64.stp_w_post",
    format = "$rt `,` $rt2 `,` $rn ` ` `[` `offset` `=` $offset `]` attr-dict `:` type($rt) `,` type($rt2) `,` type($rn) `->` type($wb)",
    mcfmt = "00 101 0 001 0 offset:7 rt2:5 {wb,rn}:5 rt:5",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct StpWPost {
    /// 第一个存的（低地址，编号 31 为零寄存器）
    #[dtype(reg = GprW)]
    pub rt: ValueId,
    /// 第二个存的（高地址，编号 31 为零寄存器）
    #[dtype(reg = GprW)]
    pub rt2: ValueId,
    /// 基址 Rn（编号 31 为 SP；与回写的 `wb` 同一个寄存器）
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 回写后的基址
    #[dtype]
    pub wb: GprXSp,
    /// 字节偏移（4 的倍数，-256..=252）
    pub offset: PairOff<4>,
}

const FORM: Form = Form { mnemonic: "stp", mode: PairMode::Post };

impl<'a> AsmParse<'a> for StpWPost {
    const MNEMONICS: &'static [&'static str] = &["stp"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.parse_store::<GprW, 4>(ssa, p).map(|(rt, rt2, rn, offset, wb)| Self { rt, rt2, rn, offset, wb, ..Self::default() })
    }
}

impl AsmPrint for StpWPost {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.print_store::<GprW>(ssa, self.rt, self.rt2, self.rn, self.offset.0)
    }
}

impl crate::MemAccess for StpWPost {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access::write(self.rn, crate::AccessSize::Fixed(Some(8)))])
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<StpWPost>(&[("stp w29, wzr, [sp], #16", 0x2882_7FFD)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<StpWPost>(&["stp w0, w1, [x2], #-260", "stp w0, x1, [x2], #8", "stp w0, w1, [x0], #16"]);
    }
}
