//! `aarch64.ldrsw_pre`：LDRSW（前变址），取字（符号扩展到 X），`ldrsw <Xt>, [<Xn|SP>, #imm]!`。汇编见 `ldst_wb.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::ldst_wb::{Form, Off9};
use super::reg::{GprX, GprXSp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// LDRSW（前变址）：取字（符号扩展到 X）
#[mlir::op(
    "aarch64.ldrsw_pre",
    format = "$rn ` ` `[` `offset` `=` $offset `]` attr-dict `:` type($rn) `->` type($rt) `,` type($wb)",
    mcfmt = "10 111 0 00 10 0 offset:9 11 {wb,rn}:5 rt:5",
    traits(CustomMemAccess),
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct LdrswPre {
    /// 取到的 Rt（编号 31 为零寄存器）
    #[dtype]
    pub rt: GprX,
    /// 基址 Rn（编号 31 为 SP；与回写的 `wb` 同一个寄存器）
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 回写后的基址
    #[dtype]
    pub wb: GprXSp,
    /// 字节偏移（-256..=255）
    pub offset: Off9,
}

const FORM: Form = Form { mnemonic: "ldrsw", pre: true };

impl<'a> AsmParse<'a> for LdrswPre {
    const MNEMONICS: &'static [&'static str] = &["ldrsw"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.parse_load(ssa, p).map(|(rt, rn, wb, offset)| Self { rt, rn, wb, offset, ..Self::default() })
    }
}

impl AsmPrint for LdrswPre {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.print_load(ssa, self.rt, self.rn, self.offset)
    }
}

impl crate::MemAccess for LdrswPre {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.offset.0, ..crate::Access::read(self.rn, crate::AccessSize::Fixed(Some(4))) }])
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<LdrswPre>(&[("ldrsw x0, [x1, #4]!", 0xB880_4C20)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdrswPre>(&["ldrsw x0, [x1, #256]!", "ldrsw x0, [x1, #1]", "ldrsw x1, [x1, #8]!", "ldrsw w0, [x1, #1]!"]);
    }
}
