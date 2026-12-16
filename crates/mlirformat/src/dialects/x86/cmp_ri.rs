//! `x86.cmp_ri`：CMP（寄存器、立即数），`cmp r, imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::{Eflags, Size};
#[allow(unused_imports)]
use super::reg::Gpr;
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// CMP：比较（减，只写标志）（寄存器、立即数）
#[mlir::op(
    "x86.cmp_ri",
    generic_only,
    mcfmt = "8: 3C ib (I) | 16: 66 3D iw (I) | 32: 3D id (I) | 64: REX.W 3D id (I) | 8: 80 /7 ib | 16: 66 81 /7 iw | 32: 81 /7 id | 64: REX.W 81 /7 id | 16: 66 83 /7 ib | 32: 83 /7 ib | 64: REX.W 83 /7 ib",
    op_en = "MI",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CmpRi {
    /// 第一个操作数的寄存器的值
    #[dtype(reg = Gpr)]
    pub dst: ValueId,
    /// 立即数（按位宽符号扩展）
    #[attr]
    pub imm: i64,
    /// 操作宽度
    #[attr]
    pub size: Size,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const FORM: Form = Form { op: "x86.cmp_ri", mnemonic: "cmp", shape: Shape::RI, carry: false, compare: true };

impl From<Fields> for CmpRi {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, imm: f.imm, size: f.size, enc: f.enc, eflags: Eflags, ..Self::default() }
    }
}

impl CmpRi {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, imm: self.imm, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for CmpRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for CmpRi {
    const MNEMONICS: &'static [&'static str] = &["cmp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for CmpRi {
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
        check_asm_mc::<CmpRi>(&[
            ("cmp rax, 1", &[0x48, 0x83, 0xF8, 0x01]),
            ("cmp rax, 1000", &[0x48, 0x3D, 0xE8, 0x03, 0x00, 0x00]),
            ("cmp ecx, 1000", &[0x81, 0xF9, 0xE8, 0x03, 0x00, 0x00]),
            ("cmp al, 5", &[0x3C, 0x05]),
            ("cmp ax, 1000", &[0x66, 0x3D, 0xE8, 0x03]),
            ("cmp r9d, -1", &[0x41, 0x83, 0xF9, 0xFF]),
            ("cmp cl, -1", &[0x80, 0xF9, 0xFF]),
            ("cmp r12, -2147483648", &[0x49, 0x81, 0xFC, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CmpRi>(&["cmp rax, 2147483648", "cmp al, 256", "cmp rax, rcx"]);
    }
}
