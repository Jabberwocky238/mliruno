//! `aarch64.stp_post`：成对存数（后变址），`stp <Rt>, <Rt2>, [<Xn|SP>], #imm`。
//!
//! 编码与共用实现见 `ldst_pair.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst_imm::Variant;
use super::ldst_pair::PairMode;
use super::ldst_pair::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// STP（后变址）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StpPost {
    /// 第一个存入的数据 Rt（编号 31 为零寄存器）
    pub rt: ValueId,
    /// 第二个存入的数据 Rt2（编号 31 为零寄存器）
    pub rt2: ValueId,
    /// 数据为 X（否则 W）
    pub wide: bool,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 回写后基址的寄存器（与 Rn 同一寄存器）
    pub wb: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form {
    op: "aarch64.stp_post",
    mnemonic: "stp",
    store: true,
    variants: &[Variant { size: 2, opc: 0, wide: false }, Variant { size: 3, opc: 2, wide: true }],
    mode: PairMode::Post,
};

impl From<Fields> for StpPost {
    fn from(f: Fields) -> Self {
        Self {
            rt: f.data,
            rt2: f.data2,
            wide: f.wide,
            rn: f.rn,
            wb: f.wb,
            offset: f.offset,
        }
    }
}

impl StpPost {
    fn fields(&self) -> Fields {
        Fields {
            data: self.rt,
            data2: self.rt2,
            wide: self.wide,
            rn: self.rn,
            wb: self.wb,
            offset: self.offset,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for StpPost {
    const NAME: &str = "stp_post";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for StpPost {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for StpPost {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for StpPost {
    const MNEMONICS: &'static [&'static str] = &["stp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for StpPost {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for StpPost {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for StpPost {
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
        check_asm_mc::<StpPost>(&[("stp x29, x30, [sp], #16", 0xA881_7BFD)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<StpPost>(&["stp x0, x1, [x2], #-1032", "stp x0, w1, [x2], #8", "stp x0, x1, [x0], #16"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for StpPost {}
impl crate::MemAccess for StpPost {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
