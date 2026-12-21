//! `aarch64.ldpsw`：成对取字并符号扩展（偏移），`ldpsw <Rt>, <Rt2>, [<Xn|SP>{, #imm}]`。
//!
//! 编码与共用实现见 `ldst_pair.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst_imm::Variant;
use super::ldst_pair::PairMode;
use super::ldst_pair::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// LDPSW（偏移）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ldpsw {
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 第一个取到的 Rt 的寄存器
    pub rt: Gpr,
    /// 第二个取到的 Rt2 的寄存器
    pub rt2: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form {
    op: "aarch64.ldpsw",
    mnemonic: "ldpsw",
    store: false,
    variants: &[Variant { size: 2, opc: 1, wide: true }],
    mode: PairMode::Offset,
};

impl From<Fields> for Ldpsw {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rt: f.rt,
            rt2: f.rt2,
            offset: f.offset,
        }
    }
}

impl Ldpsw {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rt: self.rt,
            rt2: self.rt2,
            offset: self.offset,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for Ldpsw {
    const NAME: &str = "ldpsw";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Ldpsw {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Ldpsw {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Ldpsw {
    const MNEMONICS: &'static [&'static str] = &["ldpsw"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Ldpsw {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Ldpsw {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Ldpsw {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Ldpsw>(&[("ldpsw x8, x9, [x10, #-8]", 0x697F_2548)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ldpsw>(&["ldpsw x0, x1, [x2, #2]", "ldpsw x0, w1, [x2]", "ldpsw x0, x0, [x1]", "ldpsw w0, w1, [x2]"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Ldpsw {}
impl crate::MemAccess for Ldpsw {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
