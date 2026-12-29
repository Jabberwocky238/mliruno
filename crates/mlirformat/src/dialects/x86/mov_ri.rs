//! `x86.mov_ri`：MOV（寄存器、立即数），`mov r, imm`。
//!
//! 编码与共用实现见 `mov.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::mem::Mem;
use super::mov::{Form, MovInsn, Shape};
use super::reg::{Gpr, Size};
use super::sdm::{self, EncVariant};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, SdmSrc};

/// MOV：传送（寄存器、立即数）
#[mlir::op(
    "x86.mov_ri",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct MovRi {
    /// 8 / 16 位写时目的寄存器的旧值
    pub old: Option<ValueId>,
    /// 立即数（按位宽符号扩展）
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器（位宽即操作宽度）
    #[dtype]
    pub rd: Gpr,
}

// 没有 custom 形式
impl crate::IRParse<'_> for MovRi {}

impl crate::IRPrint for MovRi {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}

impl MovInsn for MovRi {
    const FORM: Form = Form { op: "x86.mov_ri", shape: Shape::RI };

    fn old(&self) -> Option<ValueId> {
        self.old
    }

    fn imm(&self) -> i64 {
        self.imm
    }

    fn rd(&self) -> Gpr {
        self.rd
    }

    fn enc(&self) -> EncVariant {
        self.enc
    }

    fn build(_src: ValueId, old: Option<ValueId>, _mem: Mem, imm: i64, rd: Gpr, _size: Size, enc: EncVariant) -> Self {
        Self { old: old, imm: imm, enc: enc, rd: rd, ..Self::default() }
    }
}

impl MCPrint for MovRi {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        sdm::write_mc(&self.mov_args(ssa)?, out)
    }
}

impl<'a> MCParse<'a> for MovRi {
    const MATCH: &'static [(u64, u64)] = &[];
    const VARLEN: Option<SdmSrc> = Some(SdmSrc::new("x86.mov_ri", "8: B0+rb ib (OI) | 16: 66 B8+rw iw (OI) | 32: B8+rd id (OI) | 64: REX.W B8+ro io (OI) | 8: C6 /0 ib (MI) | 16: 66 C7 /0 iw (MI) | 32: C7 /0 id (MI) | 64: REX.W C7 /0 id (MI)", None));

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let d = sdm::read_mc(p)?;
        Self::mov_from_sdm(d, ssa, p)
    }
}

impl<'a> AsmParse<'a> for MovRi {
    const MNEMONICS: &'static [&'static str] = &["mov", "movabs"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        Self::mov_asm_parse(ssa, p, &rows)
    }
}

impl AsmPrint for MovRi {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        self.mov_asm_print(ssa, &p.sdm_rows())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<MovRi>(&[
            ("mov eax, 1", &[0xB8, 0x01, 0x00, 0x00, 0x00]),
            ("mov rax, 1", &[0x48, 0xC7, 0xC0, 0x01, 0x00, 0x00, 0x00]),
            ("mov rax, -1", &[0x48, 0xC7, 0xC0, 0xFF, 0xFF, 0xFF, 0xFF]),
            ("movabs rax, 4886718345", &[0x48, 0xB8, 0x89, 0x67, 0x45, 0x23, 0x01, 0x00, 0x00, 0x00]),
            ("mov al, -1", &[0xB0, 0xFF]),
            ("mov r10w, 1000", &[0x66, 0x41, 0xBA, 0xE8, 0x03]),
            ("mov r11d, 4294967295", &[0x41, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF]),
            ("mov r9, -2147483648", &[0x49, 0xC7, 0xC1, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<MovRi>(&["mov eax, 4294967296", "movabs eax, 1", "mov al, 256"]);
    }
}
