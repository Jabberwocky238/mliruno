//! `aarch64.strh_post`：STRH（后变址），存半字，`strh <Rt>, [<Xn|SP>], #imm`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::common::{Checked, Encodable};
use super::ldst_imm::{Fields, Form, Access, Mode};
use super::reg::{DataKind, Gpr};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// STRH（后变址）：存半字
#[mlir::op(
    "aarch64.strh_post",
    format = "$data `,` $rn ` ` `[` `offset` `=` $offset `]` attr-dict `:` type($data) `,` type($rn) `->` type($wb)",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct StrhPost {
    /// 存入的数据（读宽由本 op 定）
    #[dtype(reg = DataReg)]
    pub data: ValueId,
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 回写后的基址寄存器
    #[dtype]
    pub wb: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form { op: "aarch64.strh_post", mnemonic: "strh", unscaled: "sturh", store: true, variants: &[Access { size: 1, opc: 0, kind: DataKind::W }], mode: Mode::Post };

impl From<Fields> for StrhPost {
    fn from(f: Fields) -> Self {
        Self { data: f.data, rn: f.rn, wb: f.wb, offset: f.offset.imm().unwrap_or(0), ..Self::default() }
    }
}

impl StrhPost {
    fn fields(&self) -> Fields {
        Fields { data: self.data, kind: DataKind::W, rn: self.rn, wb: self.wb, offset: Lo12::Imm(self.offset), ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<StrhPost>;

impl Checked for StrhPost {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for StrhPost {
    const MNEMONICS: &'static [&'static str] = &["strh"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for StrhPost {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for StrhPost {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for StrhPost {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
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
        check_asm_mc::<StrhPost>(&[
            ("strh w0, [x1], #-2", 0x781F_E420),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<StrhPost>(&["strh w0, [x1], #-257", "strh w0, [x1, #1]", "strh w1, [x1], #8", "strh x0, [x1], #1"]);
    }
}
impl crate::MemAccess for StrhPost {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
