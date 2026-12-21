//! `riscv.lui`：LUI：装入高 20 位，`lui rd, imm`（`%hi(foo)`）。
//!
//! 编码与共用实现见 `upper.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState};

use super::upper::{Fields, Form};
use super::fixups::HI20;
use super::reg::Gpr;
use super::symbol::Hi20;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LUI：装入高 20 位
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lui {
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 20 位立即数，或符号
    pub imm: Hi20,
}

const FORM: Form = Form { op: "riscv.lui", mnemonic: "lui", modifier: "hi", fixup: HI20, opcode: 0x37, rvc: &[Rvc::Lui] };

impl From<Fields> for Lui {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, imm: f.imm }
    }
}

impl Lui {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, imm: self.imm.clone() }
    }
}

impl<'a> Op<'a> for Lui {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "lui";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Lui {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Lui {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Lui {
    const MNEMONICS: &'static [&'static str] = &["lui"];

    fn asm_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(p).map(Self::from)
    }
}

impl AsmPrint for Lui {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for Lui {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(p).map(Self::from)
    }
}

impl MCPrint for Lui {
    fn mc_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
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

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Lui {}
impl crate::MemAccess for Lui {}
