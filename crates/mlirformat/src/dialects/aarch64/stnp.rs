//! `aarch64.stnp`：成对存数（不分配缓存提示）（偏移），`stnp <Rt>, <Rt2>, [<Xn|SP>{, #imm}]`。
//!
//! 编码与共用实现见 `ldst_pair.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst_imm::Variant;
use super::ldst_pair::PairMode;
use super::ldst_pair::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// STNP（偏移）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stnp {
    /// 第一个存入的数据 Rt（编号 31 为零寄存器）
    pub rt: ValueId,
    /// 第二个存入的数据 Rt2（编号 31 为零寄存器）
    pub rt2: ValueId,
    /// 数据为 X（否则 W）
    pub wide: bool,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form {
    op: "aarch64.stnp",
    mnemonic: "stnp",
    store: true,
    variants: &[Variant { size: 2, opc: 0, wide: false }, Variant { size: 3, opc: 2, wide: true }],
    mode: PairMode::NoAlloc,
};

impl From<Fields> for Stnp {
    fn from(f: Fields) -> Self {
        Self {
            rt: f.data,
            rt2: f.data2,
            wide: f.wide,
            rn: f.rn,
            offset: f.offset,
        }
    }
}

impl Stnp {
    fn fields(&self) -> Fields {
        Fields {
            data: self.rt,
            data2: self.rt2,
            wide: self.wide,
            rn: self.rn,
            offset: self.offset,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for Stnp {
    const NAME: &str = "stnp";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Stnp {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Stnp {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Stnp {
    const MNEMONICS: &'static [&'static str] = &["stnp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Stnp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Stnp {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Stnp {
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
        check_asm_mc::<Stnp>(&[("stnp w3, w4, [x5]", 0x2800_10A3)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Stnp>(&["stnp x0, x1, [x2, #4]", "stnp x0, w1, [x2]"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Stnp {}
impl crate::MemAccess for Stnp {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
