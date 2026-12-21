//! `aarch64.ldp_post`：成对取数（后变址），`ldp <Rt>, <Rt2>, [<Xn|SP>], #imm`。
//!
//! 编码与共用实现见 `ldst_pair.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst_imm::Variant;
use super::ldst_pair::PairMode;
use super::ldst_pair::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// LDP（后变址）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LdpPost {
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 第一个取到的 Rt 的寄存器
    pub rt: Gpr,
    /// 第二个取到的 Rt2 的寄存器
    pub rt2: Gpr,
    /// 回写后基址的寄存器（与 Rn 同一寄存器）
    pub wb: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form {
    op: "aarch64.ldp_post",
    mnemonic: "ldp",
    store: false,
    variants: &[Variant { size: 2, opc: 0, wide: false }, Variant { size: 3, opc: 2, wide: true }],
    mode: PairMode::Post,
};

impl From<Fields> for LdpPost {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rt: f.rt,
            rt2: f.rt2,
            wb: f.wb,
            offset: f.offset,
        }
    }
}

impl LdpPost {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rt: self.rt,
            rt2: self.rt2,
            wb: self.wb,
            offset: self.offset,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for LdpPost {
    const NAME: &str = "ldp_post";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for LdpPost {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for LdpPost {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for LdpPost {
    const MNEMONICS: &'static [&'static str] = &["ldp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdpPost {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for LdpPost {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdpPost {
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
        check_asm_mc::<LdpPost>(&[("ldp x29, x30, [sp], #16", 0xA8C1_7BFD)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdpPost>(&["ldp x0, x1, [x2], #-1032", "ldp x0, w1, [x2], #8", "ldp x0, x0, [x1], #8", "ldp x0, x1, [x0], #16"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for LdpPost {}
impl crate::MemAccess for LdpPost {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
