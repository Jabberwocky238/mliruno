//! `x86.test_ri`：TEST（寄存器、立即数），`test r, imm`。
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

/// TEST：按位与（只写标志）（寄存器、立即数）
#[mlir::op(
    "x86.test_ri",
    generic_only,
    mcfmt = "8: A8 ib (I) | 16: 66 A9 iw (I) | 32: A9 id (I) | 64: REX.W A9 id (I) | 8: F6 /0 ib | 16: 66 F7 /0 iw | 32: F7 /0 id | 64: REX.W F7 /0 id",
    op_en = "MI",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct TestRi {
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

const FORM: Form = Form { op: "x86.test_ri", mnemonic: "test", shape: Shape::RI, carry: false, compare: true };

impl From<Fields> for TestRi {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, imm: f.imm, size: f.size, enc: f.enc, eflags: Eflags, ..Self::default() }
    }
}

impl TestRi {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, imm: self.imm, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for TestRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for TestRi {
    const MNEMONICS: &'static [&'static str] = &["test"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for TestRi {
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
        check_asm_mc::<TestRi>(&[
            ("test rax, 1", &[0x48, 0xA9, 0x01, 0x00, 0x00, 0x00]),
            ("test ecx, 1000", &[0xF7, 0xC1, 0xE8, 0x03, 0x00, 0x00]),
            ("test al, 1", &[0xA8, 0x01]),
            ("test cl, -1", &[0xF6, 0xC1, 0xFF]),
            ("test r9w, 1000", &[0x66, 0x41, 0xF7, 0xC1, 0xE8, 0x03]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<TestRi>(&["test rax, 2147483648", "test al, 256", "test rax, rcx"]);
    }
}
