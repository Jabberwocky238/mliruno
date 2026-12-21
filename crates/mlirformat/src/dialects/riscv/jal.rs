//! `riscv.jal`：JAL：跳转并链接（调用），`jal rd, foo`。
//!
//! 编码与共用实现见 `link.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::link::{Fields, Form, Kind};
use super::reg::{AnyReg, Gpr};
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// JAL：跳转并链接
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Jal {
    /// 链接寄存器（不为 x0）
    pub rd: Gpr,
    /// 目标：符号或已知偏移
    pub target: PcRel,
    /// 隐式读（返回值、调用参数，同 LLVM MIR 的 `implicit $x10`）；汇编不打印
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（物理寄存器：调用返回值、调用破坏的寄存器）；汇编不打印
    pub implicit_defs: Vec<AnyReg>,
}

const FORM: Form = Form { op: "riscv.jal", kind: Kind::Jal, rvc: &[] };

impl From<Fields> for Jal {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, target: f.target, implicit_uses: f.implicit_uses, implicit_defs: f.implicit_defs }
    }
}

impl Jal {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, target: self.target.clone(), implicit_uses: self.implicit_uses.clone(), implicit_defs: self.implicit_defs.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for Jal {
    const NAME: &str = "jal";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Jal {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Jal {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Jal {
    const MNEMONICS: &'static [&'static str] = &["jal"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Jal {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Jal {
    const MATCH: &'static [(u64, u64)] = FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Jal {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, check_rvc_rv32, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Jal>(&[
            ("jal 2048", 0x0010_00EF),
            ("jal t0, -8", 0xFF9F_F2EF),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Jal>(&["jal zero, 16", "jal ra, 3"]);
    }

    /// C 扩展（RV32）：参考编码来自 llvm-mc -triple=riscv32 -mattr=+c,+f -show-encoding
    #[test]
    fn compressed_rv32() {
        check_rvc_rv32::<Jal>(&[
            ("jal 2046", &[0xFD, 0x2F]),
            ("jal 2048", &[0xEF, 0x00, 0x10, 0x00]),
            ("jal t0, 8", &[0xEF, 0x02, 0x80, 0x00]),
        ]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Jal {}
impl crate::MemAccess for Jal {}
