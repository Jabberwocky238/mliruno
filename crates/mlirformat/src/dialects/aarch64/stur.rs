//! `aarch64.stur`：存数（不缩放偏移），`stur <Rt>, [<Xn|SP>{, #simm9}]`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::ldst_imm::{Fields, Form, Mode, Variant};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// STR（不缩放偏移）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stur {
    /// 存入的数据 Rt（编号 31 为零寄存器），按 W/X 读
    pub rt: ValueId,
    /// 数据为 X（否则 W）
    pub wide: bool,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form {
    op: "aarch64.stur",
    mnemonic: "str",
    unscaled: "stur",
    store: true,
    variants: &[Variant { size: 2, opc: 0, wide: false }, Variant { size: 3, opc: 0, wide: true }],
    mode: Mode::Unscaled,
};

impl From<Fields> for Stur {
    fn from(f: Fields) -> Self {
        Self {
            rt: f.data,
            wide: f.wide,
            rn: f.rn,
            offset: f.offset,
        }
    }
}

impl Stur {
    fn fields(&self) -> Fields {
        Fields {
            data: self.rt,
            wide: self.wide,
            rn: self.rn,
            offset: self.offset,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for Stur {
    const NAME: &str = "stur";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Stur {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Stur {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Stur {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Stur {
    const MNEMONICS: &'static [&'static str] = &["stur", "str"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Stur {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Stur {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Stur {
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
        check_asm_mc::<Stur>(&[("stur w2, [x3, #-256]", 0xB810_0062)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Stur>(&["stur x0, [x1, #256]", "stur x0, [x1], #1"]);
    }
}
