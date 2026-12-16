//! `x86.and_ri`：AND（寄存器、立即数），`and r, imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::{Eflags, Gpr};
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// AND：按位与（寄存器、立即数）
#[mlir::op(
    "x86.and_ri",
    generic_only,
    mcfmt = "8: 24 ib (I) | 16: 66 25 iw (I) | 32: 25 id (I) | 64: REX.W 25 id (I) | 8: 80 /4 ib | 16: 66 81 /4 iw | 32: 81 /4 id | 64: REX.W 81 /4 id | 16: 66 83 /4 ib | 32: 83 /4 ib | 64: REX.W 83 /4 ib",
    op_en = "MI",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct AndRi {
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

const FORM: Form = Form { op: "x86.and_ri", mnemonic: "and", shape: Shape::RI, carry: false, compare: false };

impl From<Fields> for AndRi {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, imm: f.imm, enc: f.enc, rd: f.rd, eflags: Eflags, ..Self::default() }
    }
}

impl AndRi {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, imm: self.imm, enc: self.enc, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for AndRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for AndRi {
    const MNEMONICS: &'static [&'static str] = &["and"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for AndRi {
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
        check_asm_mc::<AndRi>(&[
            ("and rax, 1", &[0x48, 0x83, 0xE0, 0x01]),
            ("and rax, 1000", &[0x48, 0x25, 0xE8, 0x03, 0x00, 0x00]),
            ("and ecx, 1000", &[0x81, 0xE1, 0xE8, 0x03, 0x00, 0x00]),
            ("and al, 5", &[0x24, 0x05]),
            ("and ax, 1000", &[0x66, 0x25, 0xE8, 0x03]),
            ("and r9d, -1", &[0x41, 0x83, 0xE1, 0xFF]),
            ("and cl, -1", &[0x80, 0xE1, 0xFF]),
            ("and r12, -2147483648", &[0x49, 0x81, 0xE4, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AndRi>(&["and rax, 2147483648", "and al, 256", "and rax, rcx"]);
    }
}
