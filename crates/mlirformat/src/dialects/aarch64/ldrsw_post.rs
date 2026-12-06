//! `aarch64.ldrsw_post`：字取数（符号扩展到 64 位）（后变址），`ldrsw <Rt>, [<Xn|SP>], #simm9`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::ldst_imm::{Fields, Form, Mode, Variant};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// LDRSW（后变址）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LdrswPost {
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 取到的 Rt 的寄存器（X；编号 31 为零寄存器）
    pub rt: Gpr,
    /// 回写后基址的寄存器（与 Rn 同一寄存器）
    pub wb: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form {
    op: "aarch64.ldrsw_post",
    mnemonic: "ldrsw",
    unscaled: "ldursw",
    store: false,
    variants: &[Variant { size: 2, opc: 2, wide: true }],
    mode: Mode::Post,
};

impl From<Fields> for LdrswPost {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rt: f.rt,
            wb: f.wb,
            offset: f.offset,
        }
    }
}

impl LdrswPost {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rt: self.rt,
            wb: self.wb,
            offset: self.offset,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for LdrswPost {
    const NAME: &str = "ldrsw_post";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for LdrswPost {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for LdrswPost {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for LdrswPost {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for LdrswPost {
    const MNEMONICS: &'static [&'static str] = &["ldrsw"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdrswPost {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for LdrswPost {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdrswPost {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<LdrswPost>(&[("ldrsw x7, [x8], #4", 0xB880_4507)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdrswPost>(&["ldrsw x0, [x1], #-257", "ldrsw x0, [x1, #1]", "ldrsw x1, [x1], #8"]);
    }
}
