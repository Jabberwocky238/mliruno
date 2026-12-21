//! `aarch64.ldr_pre`：LDR（前变址），取数，`ldr <Rt>, [<Xn|SP>, #imm]!`。
//!
//! 编码与共用实现见 `ldst_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst_imm::{Fields, Form};
use super::ldst_imm::{Access, Mode};
use super::reg::{DataKind, DataReg, FpSize};
use super::symbol::Lo12;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LDR（前变址）：取数
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LdrPre {
    /// 取到的 Rt（通用寄存器编号 31 为零寄存器）
    pub rt: DataReg,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 回写后的基址寄存器
    pub wb: Gpr,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form { op: "aarch64.ldr_pre", mnemonic: "ldr", unscaled: "ldur", store: false, variants: &[Access { size: 2, opc: 1, kind: DataKind::W }, Access { size: 3, opc: 1, kind: DataKind::X }, Access { size: 0, opc: 1, kind: DataKind::Fp(FpSize::B) }, Access { size: 1, opc: 1, kind: DataKind::Fp(FpSize::H) }, Access { size: 2, opc: 1, kind: DataKind::Fp(FpSize::S) }, Access { size: 3, opc: 1, kind: DataKind::Fp(FpSize::D) }, Access { size: 0, opc: 3, kind: DataKind::Fp(FpSize::Q) }], mode: Mode::Pre };

impl From<Fields> for LdrPre {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, rn: f.rn, wb: f.wb, offset: f.offset.imm().unwrap_or(0) }
    }
}

impl LdrPre {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, rn: self.rn, wb: self.wb, offset: Lo12::Imm(self.offset), ..Fields::default() }
    }
}

impl<'a> Op<'a> for LdrPre {
    const NAME: &str = "ldr_pre";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for LdrPre {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for LdrPre {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for LdrPre {
    const MNEMONICS: &'static [&'static str] = &["ldr"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdrPre {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for LdrPre {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1), FORM.pattern(2), FORM.pattern(3), FORM.pattern(4), FORM.pattern(5), FORM.pattern(6)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdrPre {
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
        check_asm_mc::<LdrPre>(&[
            ("ldr x0, [x1, #8]!", 0xF840_8C20),
            ("ldr w0, [x1, #0]!", 0xB840_0C20),
            ("ldr x0, [sp, #8]!", 0xF840_8FE0),
            ("ldr s0, [x1, #8]!", 0xBC40_8C20),
            ("ldr q0, [sp, #-16]!", 0x3CDF_0FE0),
            ("ldr h1, [x2, #2]!", 0x7C40_2C41),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdrPre>(&["ldr x1, [x1, #8]!", "ldr d0, [w1]", "ldr q0, [x1, #256]!"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for LdrPre {}
impl crate::MemAccess for LdrPre {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
