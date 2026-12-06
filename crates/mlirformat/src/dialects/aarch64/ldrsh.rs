//! `aarch64.ldrsh`：半字取数（符号扩展）（无符号偏移），`ldrsh <Rt>, [<Xn|SP>{, #imm}]`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::ldst_imm::{Fields, Form, Mode, Variant};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// LDRSH（无符号偏移）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ldrsh {
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 取到的 Rt 的寄存器（X/W；编号 31 为零寄存器）
    pub rt: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form {
    op: "aarch64.ldrsh",
    mnemonic: "ldrsh",
    unscaled: "ldursh",
    store: false,
    variants: &[Variant { size: 1, opc: 2, wide: true }, Variant { size: 1, opc: 3, wide: false }],
    mode: Mode::Uimm,
};

impl From<Fields> for Ldrsh {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rt: f.rt, offset: f.offset }
    }
}

impl Ldrsh {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rt: self.rt,
            offset: self.offset,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for Ldrsh {
    const NAME: &str = "ldrsh";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Ldrsh {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Ldrsh {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Ldrsh {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Ldrsh {
    const MNEMONICS: &'static [&'static str] = &["ldrsh"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Ldrsh {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Ldrsh {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Ldrsh {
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
        check_asm_mc::<Ldrsh>(&[("ldrsh x20, [x21, #4]", 0x7980_0AB4), ("ldrsh w22, [x23]", 0x79C0_02F6)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ldrsh>(&["ldrsh w0, [x1, #-1]", "ldrsh w0, [w1]", "ldrsh w0, [x1, #8]!"]);
    }
}
