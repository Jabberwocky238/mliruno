//! `aarch64.sturb`：字节存数（不缩放偏移），`sturb <Rt>, [<Xn|SP>{, #simm9}]`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::ldst_imm::{Fields, Form, Mode, Variant};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// STRB（不缩放偏移）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sturb {
    /// 存入的数据 Rt（编号 31 为零寄存器），按 W 读
    pub rt: ValueId,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form {
    op: "aarch64.sturb",
    mnemonic: "strb",
    unscaled: "sturb",
    store: true,
    variants: &[Variant { size: 0, opc: 0, wide: false }],
    mode: Mode::Unscaled,
};

impl From<Fields> for Sturb {
    fn from(f: Fields) -> Self {
        Self {
            rt: f.data,
            rn: f.rn,
            offset: f.offset,
        }
    }
}

impl Sturb {
    fn fields(&self) -> Fields {
        Fields {
            data: self.rt,
            rn: self.rn,
            offset: self.offset,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for Sturb {
    const NAME: &str = "sturb";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Sturb {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Sturb {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Sturb {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Sturb {
    const MNEMONICS: &'static [&'static str] = &["sturb", "strb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Sturb {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Sturb {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Sturb {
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
        check_asm_mc::<Sturb>(&[("sturb w14, [x15]", 0x3800_01EE)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sturb>(&["sturb w0, [x1, #256]", "sturb w0, [x1], #1", "sturb x0, [x1]"]);
    }
}
