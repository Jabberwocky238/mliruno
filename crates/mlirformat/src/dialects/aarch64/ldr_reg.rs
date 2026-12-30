//! `aarch64.ldr_reg`：取数（寄存器偏移），`ldr <Rt>, [<Xn|SP>, <Rm>{, <extend> {#amount}}]`。
//!
//! 编码与共用实现见 `ldst_reg.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::ldst_imm::Access;
use super::ldst_reg::{Fields, Form};
use super::reg::{DataKind, DataReg, FpSize};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::{Checked, Encodable};

/// LDR（寄存器偏移）
#[mlir::op(
    "aarch64.ldr_reg",
    format = "$rn `,` $rm ` ` `[` `option` `=` $option `]` (`shift` $shift^)? attr-dict `:` type($rn) `,` type($rm) `->` type($rt)",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct LdrReg {
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 偏移 Rm（编号 31 为零寄存器），按 option 以 W 或 X 读
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 取到的 Rt（通用寄存器编号 31 为零寄存器）
    #[dtype]
    pub rt: DataReg,
    /// 扩展方式：2 uxtw、3 lsl、6 sxtw、7 sxtx
    pub option: u8,
    /// 偏移再左移访问大小的 log2 位（S）
    pub shift: bool,
}

const FORM: Form = Form {
    op: "aarch64.ldr_reg",
    mnemonic: "ldr",
    store: false,
    variants: &[Access { size: 2, opc: 1, kind: DataKind::W }, Access { size: 3, opc: 1, kind: DataKind::X }, Access { size: 2, opc: 1, kind: DataKind::Fp(FpSize::S) }, Access { size: 3, opc: 1, kind: DataKind::Fp(FpSize::D) }, Access { size: 0, opc: 3, kind: DataKind::Fp(FpSize::Q) }, Access { size: 1, opc: 1, kind: DataKind::Fp(FpSize::H) }],
};

impl From<Fields> for LdrReg {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            rt: f.rt,
            option: f.option,
            shift: f.shift,
            ..Self::default()
        }
    }
}

impl LdrReg {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            rt: self.rt,
            option: self.option,
            shift: self.shift,
            ..Fields::default()
        }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<LdrReg>;

impl Checked for LdrReg {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for LdrReg {
    const MNEMONICS: &'static [&'static str] = &["ldr"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdrReg {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for LdrReg {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1), FORM.pattern(2), FORM.pattern(3), FORM.pattern(4), FORM.pattern(5)];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdrReg {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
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
        check_asm_mc::<LdrReg>(&[("ldr x0, [x1, x2]", 0xF862_6820), ("ldr w0, [x1, w2, sxtw #2]", 0xB862_D820), ("ldr x0, [x1, x2, sxtx]", 0xF862_E820), ("ldr s0, [x1, w2, sxtw #2]", 0xBC62_D820), ("ldr d0, [x1, x2]", 0xFC62_6820), ("ldr d0, [x1, x2, lsl #3]", 0xFC62_7820), ("ldr h0, [x1, x2, lsl #1]", 0x7C62_7820), ("ldr q0, [x1, x2, lsl #4]", 0x3CE2_7820)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdrReg>(&["ldr x0, [x1, x2, uxtx #0]", "ldr x0, [x1, w2]", "ldr x0, [x1, x2, lsl #5]", "ldr x0, [w1, x2]", "ldr q0, [x1, x2, lsl #3]"]);
    }
}
impl crate::MemAccess for LdrReg {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
