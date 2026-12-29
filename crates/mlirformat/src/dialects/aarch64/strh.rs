//! `aarch64.strh`：STRH（偏移），存半字，`strh <Rt>, [<Xn|SP>{, #imm | , :lo12:sym}]`，不缩放时 `sturh`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{Checked, Encodable};
use super::ldst_imm::{Fields, Form, Access, Mode};
use super::reg::DataKind;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// STRH（偏移）：存半字
#[mlir::op(
    "aarch64.strh",
    format = "$data `,` $rn ` ` `[` `offset` `=` $offset `]` (`unscaled` $unscaled^)? attr-dict `:` type($data) `,` type($rn) `->` `(` `)`",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct Strh {
    /// 存入的数据（读宽由本 op 定）
    #[dtype(reg = DataReg)]
    pub data: ValueId,
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 字节偏移，或 `:lo12:` 符号
    pub offset: Lo12,
    /// 偏移也能缩放时强制用不缩放编码（`ldur` 一类）
    pub unscaled: bool,
}

const FORM: Form = Form { op: "aarch64.strh", mnemonic: "strh", unscaled: "sturh", store: true, variants: &[Access { size: 1, opc: 0, kind: DataKind::W }], mode: Mode::Offset };

impl From<Fields> for Strh {
    fn from(f: Fields) -> Self {
        Self { data: f.data, rn: f.rn, offset: f.offset, unscaled: f.unscaled, ..Self::default() }
    }
}

impl Strh {
    fn fields(&self) -> Fields {
        Fields { data: self.data, kind: DataKind::W, rn: self.rn, offset: self.offset.clone(), unscaled: self.unscaled, ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<Strh>;

impl Checked for Strh {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for Strh {
    const MNEMONICS: &'static [&'static str] = &["strh", "sturh"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Strh {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Strh {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1)];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Strh {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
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
        check_asm_mc::<Strh>(&[
            ("strh w16, [x17, #8190]", 0x793F_FE30),
            ("sturh w12, [x13, #1]", 0x7800_11AC),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Strh>(&["strh w0, [x1, #-257]", "strh w0, [w1]", "strh w0, [x1, #8]!", "sturh w0, [x1, #256]", "sturh w0, [x1], #1", "sturh w0, [x1, :lo12:foo]", "strh w0, [x1, :lo12:]", "strh x0, [x1]", "sturh x0, [x1]"]);
    }
}
impl crate::MemAccess for Strh {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
