//! `aarch64.strh`：半字存数（无符号偏移），`strh <Rt>, [<Xn|SP>{, #imm}]`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::ldst_imm::{Fields, Form, Mode, Variant};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// STRH（无符号偏移）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Strh {
    /// 存入的数据 Rt（编号 31 为零寄存器），按 W 读
    pub rt: ValueId,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form {
    op: "aarch64.strh",
    mnemonic: "strh",
    unscaled: "sturh",
    store: true,
    variants: &[Variant { size: 1, opc: 0, wide: false }],
    mode: Mode::Uimm,
};

impl From<Fields> for Strh {
    fn from(f: Fields) -> Self {
        Self {
            rt: f.data,
            rn: f.rn,
            offset: f.offset,
        }
    }
}

impl Strh {
    fn fields(&self) -> Fields {
        Fields {
            data: self.rt,
            rn: self.rn,
            offset: self.offset,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for Strh {
    const NAME: &str = "strh";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Strh {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Strh {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Strh {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Strh {
    const MNEMONICS: &'static [&'static str] = &["strh"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Strh {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Strh {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Strh {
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
        check_asm_mc::<Strh>(&[("strh w16, [x17, #8190]", 0x793F_FE30)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Strh>(&["strh w0, [x1, #-1]", "strh w0, [w1]", "strh w0, [x1, #8]!", "strh x0, [x1]"]);
    }
}
