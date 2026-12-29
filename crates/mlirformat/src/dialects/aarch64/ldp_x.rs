//! `aarch64.ldp_x`：成对取 X 寄存器（偏移），`ldp <Xt>, <Xt2>, [<Xn|SP>{, #imm}]`。汇编见 `ldst_pair.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::ldst_pair::{Form, PairMode};
use super::reg::{GprX, GprXSp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, PairOff, ParseError, PrintError};

/// LDP：成对取 X 寄存器（偏移）
#[mlir::op(
    "aarch64.ldp_x",
    format = "$rn ` ` `[` `offset` `=` $offset `]` attr-dict `:` type($rn) `->` type($rt) `,` type($rt2)",
    mcfmt = "10 101 0 010 1 offset:7 rt2:5 rn:5 rt:5",
    traits(CustomMemAccess),
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct LdpX {
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 第一个取到的（低地址）
    #[dtype]
    pub rt: GprX,
    /// 第二个取到的（高地址）
    #[dtype]
    pub rt2: GprX,
    /// 字节偏移（8 的倍数，-512..=504）
    pub offset: PairOff<8>,
}

const FORM: Form = Form { mnemonic: "ldp", mode: PairMode::Offset };

impl<'a> AsmParse<'a> for LdpX {
    const MNEMONICS: &'static [&'static str] = &["ldp"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.parse_load(ssa, p).map(|(rn, offset, rt, rt2, _)| Self { rn, offset, rt, rt2, ..Self::default() })
    }
}

impl AsmPrint for LdpX {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.print_load(ssa, self.rt, self.rt2, self.rn, self.offset.0)
    }
}

impl crate::MemAccess for LdpX {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.offset.0, ..crate::Access::read(self.rn, crate::AccessSize::Fixed(Some(16))) }])
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<LdpX>(&[("ldp x0, x1, [x2]", 0xA940_0440), ("ldp x0, x1, [sp, #16]", 0xA941_07E0)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdpX>(&["ldp x0, x1, [x2, #4]", "ldp x0, w1, [x2]", "ldp w0, w1, [x2]", "ldp x0, x0, [x1]"]);
    }
}
