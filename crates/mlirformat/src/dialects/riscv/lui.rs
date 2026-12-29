//! `riscv.lui`：LUI：装入高 20 位，`lui rd, imm`（`%hi(foo)`）。
//!
//! 编码与共用实现见 `upper.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::c_lui::CLui;
use super::rvc::Rvc;
use super::upper::{Fields, Form};
use super::fixups::HI20;
use super::reg::Gpr;
use super::symbol::Hi20;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, ImmIn, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// LUI：装入高 20 位
#[mlir::op(
    "riscv.lui",
    format = "$imm attr-dict `:` `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Lui {
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 20 位立即数，或符号
    pub imm: Hi20,
}

const FORM: Form = Form { op: "riscv.lui", mnemonic: "lui", modifier: "hi", fixup: HI20, opcode: 0x37 };

impl From<Fields> for Lui {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, imm: f.imm, ..Self::default() }
    }
}

impl Lui {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, imm: self.imm.clone() }
    }
}

impl<'a> AsmParse<'a> for Lui {
    const MNEMONICS: &'static [&'static str] = &["lui"];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(p).map(Self::from)
    }
}

impl AsmPrint for Lui {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for Lui {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(p).map(Self::from)
    }
}

impl MCPrint for Lui {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        if let Hi20::Imm(v) = self.imm
            && c.put(CLui { rd: self.rd.into(), imm: ImmIn(if v >= 0x8_0000 { v - 0x10_0000 } else { v }), ..Default::default() })
        {
            return Ok(());
        }
        FORM.mc_print(&self.fields(), out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, check_rvc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Lui>(&[
            ("lui a0, 74565", 0x1234_5537),
            ("lui a0, 1048575", 0xFFFF_F537),
            ("lui a0, 0", 0x0000_0537),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Lui>(&["lui a0, 1048576", "lui a0, -1"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Lui>(&[
            ("lui a0, 1", &[0x05, 0x65]),
            ("lui a0, 31", &[0x7D, 0x65]),
            ("lui a0, 1048575", &[0x7D, 0x75]),
            ("lui a0, 1048544", &[0x01, 0x75]),
            ("lui a0, 32", &[0x37, 0x05, 0x02, 0x00]),
            ("lui sp, 1", &[0x37, 0x11, 0x00, 0x00]),
            ("lui zero, 1", &[0x37, 0x10, 0x00, 0x00]),
        ]);
    }
}