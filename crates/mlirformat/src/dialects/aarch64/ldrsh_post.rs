//! `aarch64.ldrsh_post`：LDRSH（后变址），取半字（符号扩展），`ldrsh <Rt>, [<Xn|SP>], #imm`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst_imm::{Fields, Form};
use super::ldst_imm::{Access, Mode};
use super::reg::{DataKind, DataReg};
use super::symbol::Lo12;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LDRSH（后变址）：取半字（符号扩展）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LdrshPost {
    /// 取到的 Rt（通用寄存器编号 31 为零寄存器）
    pub rt: DataReg,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 回写后的基址寄存器
    pub wb: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form { op: "aarch64.ldrsh_post", mnemonic: "ldrsh", unscaled: "ldursh", store: false, variants: &[Access { size: 1, opc: 2, kind: DataKind::X }, Access { size: 1, opc: 3, kind: DataKind::W }], mode: Mode::Post };

impl From<Fields> for LdrshPost {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, rn: f.rn, wb: f.wb, offset: f.offset.imm().unwrap_or(0) }
    }
}

impl LdrshPost {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, rn: self.rn, wb: self.wb, offset: Lo12::Imm(self.offset), ..Fields::default() }
    }
}

impl<'a> Op<'a> for LdrshPost {
    const NAME: &str = "ldrsh_post";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for LdrshPost {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for LdrshPost {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for LdrshPost {
    const MNEMONICS: &'static [&'static str] = &["ldrsh"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdrshPost {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for LdrshPost {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdrshPost {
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
        check_asm_mc::<LdrshPost>(&[
            ("ldrsh w0, [x1], #-4", 0x78DF_C420),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdrshPost>(&["ldrsh w0, [x1], #-257", "ldrsh w0, [x1, #1]", "ldrsh w1, [x1], #8"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for LdrshPost {}
impl crate::MemAccess for LdrshPost {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
