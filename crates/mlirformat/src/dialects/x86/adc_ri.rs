//! `x86.adc_ri`：ADC（寄存器、立即数），`adc r, imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::{Eflags, Gpr};
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// ADC：带进位加（寄存器、立即数）
#[mlir::op(
    "x86.adc_ri",
    generic_only,
    mcfmt = "8: 14 ib (I) | 16: 66 15 iw (I) | 32: 15 id (I) | 64: REX.W 15 id (I) | 8: 80 /2 ib | 16: 66 81 /2 iw | 32: 81 /2 id | 64: REX.W 81 /2 id | 16: 66 83 /2 ib | 32: 83 /2 ib | 64: REX.W 83 /2 ib",
    op_en = "MI",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct AdcRi {
    /// 第一个（目的）操作数的寄存器的值
    #[dtype(reg = Gpr)]
    pub dst: ValueId,
    /// 读入的条件标志（进位）
    #[dtype(reg = Eflags)]
    pub flags: ValueId,
    /// 立即数（按位宽符号扩展）
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器（同第一个操作数）
    #[dtype]
    pub rd: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const FORM: Form = Form { op: "x86.adc_ri", mnemonic: "adc", shape: Shape::RI, carry: true, compare: false };

impl From<Fields> for AdcRi {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, flags: f.flags, imm: f.imm, enc: f.enc, rd: f.rd, eflags: Eflags, ..Self::default() }
    }
}

impl AdcRi {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, flags: self.flags, imm: self.imm, enc: self.enc, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for AdcRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for AdcRi {
    const MNEMONICS: &'static [&'static str] = &["adc"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for AdcRi {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, &p.sdm_rows())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<AdcRi>(&[
            ("adc rax, 1", &[0x48, 0x83, 0xD0, 0x01]),
            ("adc rax, 1000", &[0x48, 0x15, 0xE8, 0x03, 0x00, 0x00]),
            ("adc ecx, 1000", &[0x81, 0xD1, 0xE8, 0x03, 0x00, 0x00]),
            ("adc al, 5", &[0x14, 0x05]),
            ("adc ax, 1000", &[0x66, 0x15, 0xE8, 0x03]),
            ("adc r9d, -1", &[0x41, 0x83, 0xD1, 0xFF]),
            ("adc cl, -1", &[0x80, 0xD1, 0xFF]),
            ("adc r12, -2147483648", &[0x49, 0x81, 0xD4, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AdcRi>(&["adc rax, 2147483648", "adc al, 256", "adc rax, rcx"]);
    }
}
