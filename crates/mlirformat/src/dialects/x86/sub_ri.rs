//! `x86.sub_ri`：SUB（寄存器、立即数），`sub r, imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::{Eflags, Gpr};
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// SUB：减（寄存器、立即数）
#[mlir::op(
    "x86.sub_ri",
    generic_only,
    mcfmt = "8: 2C ib (I) | 16: 66 2D iw (I) | 32: 2D id (I) | 64: REX.W 2D id (I) | 8: 80 /5 ib | 16: 66 81 /5 iw | 32: 81 /5 id | 64: REX.W 81 /5 id | 16: 66 83 /5 ib | 32: 83 /5 ib | 64: REX.W 83 /5 ib",
    op_en = "MI",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SubRi {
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

const FORM: Form = Form { op: "x86.sub_ri", mnemonic: "sub", shape: Shape::RI, carry: false, compare: false };

impl From<Fields> for SubRi {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, imm: f.imm, enc: f.enc, rd: f.rd, eflags: Eflags, ..Self::default() }
    }
}

impl SubRi {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, imm: self.imm, enc: self.enc, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for SubRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for SubRi {
    const MNEMONICS: &'static [&'static str] = &["sub"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for SubRi {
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
        check_asm_mc::<SubRi>(&[
            ("sub rax, 1", &[0x48, 0x83, 0xE8, 0x01]),
            ("sub rax, 1000", &[0x48, 0x2D, 0xE8, 0x03, 0x00, 0x00]),
            ("sub ecx, 1000", &[0x81, 0xE9, 0xE8, 0x03, 0x00, 0x00]),
            ("sub al, 5", &[0x2C, 0x05]),
            ("sub ax, 1000", &[0x66, 0x2D, 0xE8, 0x03]),
            ("sub r9d, -1", &[0x41, 0x83, 0xE9, 0xFF]),
            ("sub cl, -1", &[0x80, 0xE9, 0xFF]),
            ("sub r12, -2147483648", &[0x49, 0x81, 0xEC, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SubRi>(&["sub rax, 2147483648", "sub al, 256", "sub rax, rcx"]);
    }
}
