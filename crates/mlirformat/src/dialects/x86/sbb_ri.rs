//! `x86.sbb_ri`：SBB（寄存器、立即数），`sbb r, imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::{Eflags, Gpr};
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// SBB：带借位减（寄存器、立即数）
#[mlir::op(
    "x86.sbb_ri",
    generic_only,
    mcfmt = "8: 1C ib (I) | 16: 66 1D iw (I) | 32: 1D id (I) | 64: REX.W 1D id (I) | 8: 80 /3 ib | 16: 66 81 /3 iw | 32: 81 /3 id | 64: REX.W 81 /3 id | 16: 66 83 /3 ib | 32: 83 /3 ib | 64: REX.W 83 /3 ib",
    op_en = "MI",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SbbRi {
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

const FORM: Form = Form { op: "x86.sbb_ri", mnemonic: "sbb", shape: Shape::RI, carry: true, compare: false };

impl From<Fields> for SbbRi {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, flags: f.flags, imm: f.imm, enc: f.enc, rd: f.rd, eflags: Eflags, ..Self::default() }
    }
}

impl SbbRi {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, flags: self.flags, imm: self.imm, enc: self.enc, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for SbbRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for SbbRi {
    const MNEMONICS: &'static [&'static str] = &["sbb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for SbbRi {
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
        check_asm_mc::<SbbRi>(&[
            ("sbb rax, 1", &[0x48, 0x83, 0xD8, 0x01]),
            ("sbb rax, 1000", &[0x48, 0x1D, 0xE8, 0x03, 0x00, 0x00]),
            ("sbb ecx, 1000", &[0x81, 0xD9, 0xE8, 0x03, 0x00, 0x00]),
            ("sbb al, 5", &[0x1C, 0x05]),
            ("sbb ax, 1000", &[0x66, 0x1D, 0xE8, 0x03]),
            ("sbb r9d, -1", &[0x41, 0x83, 0xD9, 0xFF]),
            ("sbb cl, -1", &[0x80, 0xD9, 0xFF]),
            ("sbb r12, -2147483648", &[0x49, 0x81, 0xDC, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SbbRi>(&["sbb rax, 2147483648", "sbb al, 256", "sbb rax, rcx"]);
    }
}
