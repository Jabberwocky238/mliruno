//! `x86.xor_ri`：XOR（寄存器、立即数），`xor r, imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::{Eflags, Gpr};
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// XOR：按位异或（寄存器、立即数）
#[mlir::op(
    "x86.xor_ri",
    generic_only,
    mcfmt = "8: 34 ib (I) | 16: 66 35 iw (I) | 32: 35 id (I) | 64: REX.W 35 id (I) | 8: 80 /6 ib | 16: 66 81 /6 iw | 32: 81 /6 id | 64: REX.W 81 /6 id | 16: 66 83 /6 ib | 32: 83 /6 ib | 64: REX.W 83 /6 ib",
    op_en = "MI",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct XorRi {
    /// 第一个（目的）操作数的寄存器的值
    #[dtype(reg = Gpr)]
    pub dst: ValueId,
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

const FORM: Form = Form { op: "x86.xor_ri", mnemonic: "xor", shape: Shape::RI, carry: false, compare: false };

impl From<Fields> for XorRi {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, imm: f.imm, enc: f.enc, rd: f.rd, eflags: Eflags, ..Self::default() }
    }
}

impl XorRi {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, imm: self.imm, enc: self.enc, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for XorRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for XorRi {
    const MNEMONICS: &'static [&'static str] = &["xor"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for XorRi {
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
        check_asm_mc::<XorRi>(&[
            ("xor rax, 1", &[0x48, 0x83, 0xF0, 0x01]),
            ("xor rax, 1000", &[0x48, 0x35, 0xE8, 0x03, 0x00, 0x00]),
            ("xor ecx, 1000", &[0x81, 0xF1, 0xE8, 0x03, 0x00, 0x00]),
            ("xor al, 5", &[0x34, 0x05]),
            ("xor ax, 1000", &[0x66, 0x35, 0xE8, 0x03]),
            ("xor r9d, -1", &[0x41, 0x83, 0xF1, 0xFF]),
            ("xor cl, -1", &[0x80, 0xF1, 0xFF]),
            ("xor r12, -2147483648", &[0x49, 0x81, 0xF4, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<XorRi>(&["xor rax, 2147483648", "xor al, 256", "xor rax, rcx"]);
    }
}
