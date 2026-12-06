//! `aarch64.ldrh`：半字取数（零扩展）（无符号偏移），`ldrh <Rt>, [<Xn|SP>{, #imm}]`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::ldst_imm::{Fields, Form, Mode, Variant};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// LDRH（无符号偏移）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ldrh {
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 取到的 Rt 的寄存器（W；编号 31 为零寄存器）
    pub rt: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form {
    op: "aarch64.ldrh",
    mnemonic: "ldrh",
    unscaled: "ldurh",
    store: false,
    variants: &[Variant { size: 1, opc: 1, wide: false }],
    mode: Mode::Uimm,
};

impl From<Fields> for Ldrh {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rt: f.rt, offset: f.offset }
    }
}

impl Ldrh {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rt: self.rt,
            offset: self.offset,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for Ldrh {
    const NAME: &str = "ldrh";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Ldrh {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Ldrh {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Ldrh {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Ldrh {
    const MNEMONICS: &'static [&'static str] = &["ldrh"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Ldrh {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Ldrh {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Ldrh {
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
        check_asm_mc::<Ldrh>(&[("ldrh w18, [x19, #2]", 0x7940_0672)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ldrh>(&["ldrh w0, [x1, #-1]", "ldrh w0, [w1]", "ldrh w0, [x1, #8]!", "ldrh x0, [x1]"]);
    }
}
