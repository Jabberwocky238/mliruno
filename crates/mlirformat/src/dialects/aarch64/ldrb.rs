//! `aarch64.ldrb`：LDRB（偏移），取字节（零扩展），`ldrb <Rt>, [<Xn|SP>{, #imm | , :lo12:sym}]`，不缩放时 `ldurb`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst_imm::{Fields, Form};
use super::ldst_imm::{Access, Mode};
use super::reg::{DataKind, DataReg};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LDRB（偏移）：取字节（零扩展）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ldrb {
    /// 取到的 Rt（通用寄存器编号 31 为零寄存器）
    pub rt: DataReg,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 字节偏移，或 `:lo12:` 符号
    pub offset: Lo12,
    /// 偏移也能缩放时强制用不缩放编码（`ldur` 一类）
    pub unscaled: bool,
}

const FORM: Form = Form { op: "aarch64.ldrb", mnemonic: "ldrb", unscaled: "ldurb", store: false, variants: &[Access { size: 0, opc: 1, kind: DataKind::W }], mode: Mode::Offset };

impl From<Fields> for Ldrb {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, rn: f.rn, offset: f.offset, unscaled: f.unscaled }
    }
}

impl Ldrb {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, rn: self.rn, offset: self.offset.clone(), unscaled: self.unscaled, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Ldrb {
    const NAME: &str = "ldrb";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Ldrb {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Ldrb {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Ldrb {
    const MNEMONICS: &'static [&'static str] = &["ldrb", "ldurb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Ldrb {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Ldrb {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Ldrb {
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
        check_asm_mc::<Ldrb>(&[
            ("ldrb w10, [x11, #1]", 0x3940_056A),
            ("ldurb w4, [x5, #255]", 0x384F_F0A4),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ldrb>(&["ldrb w0, [x1, #-257]", "ldrb w0, [w1]", "ldrb w0, [x1, #8]!", "ldurb w0, [x1, #256]", "ldurb w0, [x1], #1", "ldurb w0, [x1, :lo12:foo]", "ldrb w0, [x1, :lo12:]", "ldrb x0, [x1]", "ldurb x0, [x1]"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Ldrb {}
impl crate::MemAccess for Ldrb {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
