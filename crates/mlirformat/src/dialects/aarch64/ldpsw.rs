//! `aarch64.ldpsw`：成对取 32 位数、符号扩展到 X（偏移），`ldpsw <Xt>, <Xt2>, [<Xn|SP>{, #imm}]`。汇编见 `ldst_pair.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::ldst_pair::{Form, PairMode};
use super::reg::{GprX, GprXSp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, PairOff, ParseError, PrintError};

/// LDPSW：成对取 32 位数、符号扩展到 X（偏移）
#[mlir::op(
    "aarch64.ldpsw",
    format = "$rn ` ` `[` `offset` `=` $offset `]` attr-dict `:` type($rn) `->` type($rt) `,` type($rt2)",
    mcfmt = "01 101 0 010 1 offset:7 rt2:5 rn:5 rt:5",
    traits(CustomMemAccess),
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct Ldpsw {
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 第一个取到的（低地址）
    #[dtype]
    pub rt: GprX,
    /// 第二个取到的（高地址）
    #[dtype]
    pub rt2: GprX,
    /// 字节偏移（4 的倍数，-256..=252）
    pub offset: PairOff<4>,
}

const FORM: Form = Form { mnemonic: "ldpsw", mode: PairMode::Offset };

impl<'a> AsmParse<'a> for Ldpsw {
    const MNEMONICS: &'static [&'static str] = &["ldpsw"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.parse_load(ssa, p).map(|(rn, offset, rt, rt2, _)| Self { rn, offset, rt, rt2, ..Self::default() })
    }
}

impl AsmPrint for Ldpsw {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.print_load(ssa, self.rt, self.rt2, self.rn, self.offset.0)
    }
}

impl crate::MemAccess for Ldpsw {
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
        check_asm_mc::<Ldpsw>(&[("ldpsw x8, x9, [x10, #-8]", 0x697F_2548)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ldpsw>(&["ldpsw x0, x1, [x2, #2]", "ldpsw x0, w1, [x2]", "ldpsw x0, x0, [x1]", "ldpsw w0, w1, [x2]"]);
    }
}
