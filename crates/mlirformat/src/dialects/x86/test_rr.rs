//! `x86.test_rr`：TEST（寄存器、寄存器），`test r, r`。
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

/// TEST：按位与（只写标志）（寄存器、寄存器）
#[mlir::op(
    "x86.test_rr",
    generic_only,
    mcfmt = "8: 84 /r | 16: 66 85 /r | 32: 85 /r | 64: REX.W 85 /r",
    op_en = "MR",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct TestRr {
    /// 第一个操作数的寄存器的值
    #[dtype(reg = Gpr)]
    pub dst: ValueId,
    /// 源寄存器的值
    #[dtype(reg = Gpr)]
    pub src: ValueId,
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

const FORM: Form = Form { op: "x86.test_rr", mnemonic: "test", shape: Shape::RR, carry: false, compare: true };

impl From<Fields> for TestRr {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, src: f.src, size: f.size, enc: f.enc, eflags: Eflags, ..Self::default() }
    }
}

impl TestRr {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, src: self.src, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for TestRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for TestRr {
    const MNEMONICS: &'static [&'static str] = &["test"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for TestRr {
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
        check_asm_mc::<TestRr>(&[
            ("test rax, rcx", &[0x48, 0x85, 0xC8]),
            ("test eax, ecx", &[0x85, 0xC8]),
            ("test ax, cx", &[0x66, 0x85, 0xC8]),
            ("test al, cl", &[0x84, 0xC8]),
            ("test r8, r9", &[0x4D, 0x85, 0xC8]),
            ("test r8b, sil", &[0x41, 0x84, 0xF0]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<TestRr>(&["test rax, ecx", "test rax, 1"]);
    }
}
