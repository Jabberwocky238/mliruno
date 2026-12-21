//! `aarch64.strb_pre`：STRB（前变址），存字节，`strb <Rt>, [<Xn|SP>, #imm]!`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst_imm::{Fields, Form};
use super::ldst_imm::{Access, Mode};
use super::reg::DataKind;
use super::symbol::Lo12;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// STRB（前变址）：存字节
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StrbPre {
    /// 存入的数据（读宽由本 op 定）
    pub data: ValueId,
    /// 数据寄存器的种类与宽度
    pub kind: DataKind,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 回写后的基址寄存器
    pub wb: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form { op: "aarch64.strb_pre", mnemonic: "strb", unscaled: "sturb", store: true, variants: &[Access { size: 0, opc: 0, kind: DataKind::W }], mode: Mode::Pre };

impl From<Fields> for StrbPre {
    fn from(f: Fields) -> Self {
        Self { data: f.data, kind: f.kind, rn: f.rn, wb: f.wb, offset: f.offset.imm().unwrap_or(0) }
    }
}

impl StrbPre {
    fn fields(&self) -> Fields {
        Fields { data: self.data, kind: self.kind, rn: self.rn, wb: self.wb, offset: Lo12::Imm(self.offset), ..Fields::default() }
    }
}

impl<'a> Op<'a> for StrbPre {
    const NAME: &str = "strb_pre";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for StrbPre {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for StrbPre {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for StrbPre {
    const MNEMONICS: &'static [&'static str] = &["strb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for StrbPre {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for StrbPre {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for StrbPre {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<StrbPre>(&[
            ("strb w0, [x1, #1]!", 0x3800_1C20),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<StrbPre>(&["strb w0, [x1, #256]!", "strb w0, [x1, #1]", "strb w1, [x1, #8]!", "strb x0, [x1, #1]!"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for StrbPre {}
impl crate::MemAccess for StrbPre {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
