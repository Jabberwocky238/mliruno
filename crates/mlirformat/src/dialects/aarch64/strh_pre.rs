//! `aarch64.strh_pre`：STRH（前变址），存半字，`strh <Wt>, [<Xn|SP>, #imm]!`。汇编见 `ldst_wb.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::ldst_wb::{Form, Off9};
use super::reg::{GprW, GprXSp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// STRH（前变址）：存半字
#[mlir::op(
    "aarch64.strh_pre",
    format = "$data `,` $rn ` ` `[` `offset` `=` $offset `]` attr-dict `:` type($data) `,` type($rn) `->` type($wb)",
    mcfmt = "01 111 0 00 00 0 offset:9 11 {wb,rn}:5 data:5",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct StrhPre {
    /// 存入的数据（编号 31 为零寄存器）
    #[dtype(reg = GprW)]
    pub data: ValueId,
    /// 基址 Rn（编号 31 为 SP；与回写的 `wb` 同一个寄存器）
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 回写后的基址
    #[dtype]
    pub wb: GprXSp,
    /// 字节偏移（-256..=255）
    pub offset: Off9,
}

const FORM: Form = Form { mnemonic: "strh", pre: true };

impl<'a> AsmParse<'a> for StrhPre {
    const MNEMONICS: &'static [&'static str] = &["strh"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.parse_store::<GprW>(ssa, p).map(|(data, rn, wb, offset)| Self { data, rn, wb, offset, ..Self::default() })
    }
}

impl AsmPrint for StrhPre {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.print_store::<GprW>(ssa, self.data, self.rn, self.offset)
    }
}

impl crate::MemAccess for StrhPre {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.offset.0, ..crate::Access::write(self.rn, crate::AccessSize::Fixed(Some(2))) }])
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<StrhPre>(&[("strh w0, [x1, #2]!", 0x7800_2C20)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<StrhPre>(&["strh w0, [x1, #256]!", "strh w0, [x1, #1]", "strh w1, [x1, #8]!", "strh x0, [x1, #1]!"]);
    }
}
