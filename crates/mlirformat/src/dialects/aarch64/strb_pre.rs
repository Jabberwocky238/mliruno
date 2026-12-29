//! `aarch64.strb_pre`：STRB（前变址），存字节，`strb <Wt>, [<Xn|SP>, #imm]!`。汇编见 `ldst_wb.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::ldst_wb::{Form, Off9};
use super::reg::{GprW, GprXSp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// STRB（前变址）：存字节
#[mlir::op(
    "aarch64.strb_pre",
    format = "$data `,` $rn ` ` `[` `offset` `=` $offset `]` attr-dict `:` type($data) `,` type($rn) `->` type($wb)",
    mcfmt = "00 111 0 00 00 0 offset:9 11 {wb,rn}:5 data:5",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct StrbPre {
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

const FORM: Form = Form { mnemonic: "strb", pre: true };

impl<'a> AsmParse<'a> for StrbPre {
    const MNEMONICS: &'static [&'static str] = &["strb"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.parse_store::<GprW>(ssa, p).map(|(data, rn, wb, offset)| Self { data, rn, wb, offset, ..Self::default() })
    }
}

impl AsmPrint for StrbPre {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.print_store::<GprW>(ssa, self.data, self.rn, self.offset)
    }
}

impl crate::MemAccess for StrbPre {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.offset.0, ..crate::Access::write(self.rn, crate::AccessSize::Fixed(Some(1))) }])
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<StrbPre>(&[("strb w0, [x1, #1]!", 0x3800_1C20)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<StrbPre>(&["strb w0, [x1, #256]!", "strb w0, [x1, #1]", "strb w1, [x1, #8]!", "strb x0, [x1, #1]!"]);
    }
}
