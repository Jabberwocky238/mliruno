//! `riscv.c_jal`：C.JAL（C 扩展，只在 RV32）：压缩的跳转并链接（调用），`c.jal foo`，链接寄存器为 ra，±2KB。
//! 注册了它，`jal ra, ..` 就编成 16 位。
//!
//! 编码与共用实现见 `link.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::link::{Fields, Form, Kind};
use super::reg::{AnyReg, Gpr};
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// C.JAL：跳转并链接（结果是 ra）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CJal {
    /// 目标：符号或已知偏移（±2KB）
    pub target: PcRel,
    /// 隐式读（返回值、调用参数，同 LLVM MIR 的 `implicit $x10`）；汇编不打印
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（物理寄存器：调用返回值、调用破坏的寄存器）；汇编不打印
    pub implicit_defs: Vec<AnyReg>,
}

const FORM: Form = Form { op: "riscv.c_jal", kind: Kind::CJal, rvc: &[] };

impl From<Fields> for CJal {
    fn from(f: Fields) -> Self {
        Self { target: f.target, implicit_uses: f.implicit_uses, implicit_defs: f.implicit_defs }
    }
}

impl CJal {
    fn fields(&self) -> Fields {
        Fields { rd: Gpr::RA, target: self.target.clone(), implicit_uses: self.implicit_uses.clone(), implicit_defs: self.implicit_defs.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for CJal {
    const NAME: &str = "c_jal";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for CJal {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for CJal {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for CJal {
    const MNEMONICS: &'static [&'static str] = &["c.jal"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CJal {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for CJal {
    const MATCH: &'static [(u64, u64)] = FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CJal {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_c, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv32 -mattr=+c -show-encoding
    #[test]
    fn encodings() {
        check_c::<CJal>(&[("c.jal 2046", &[0xFD, 0x2F]), ("c.jal -2048", &[0x01, 0x30]), ("c.jal 0", &[0x01, 0x20])]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CJal>(&["c.jal 2048", "c.jal 3", "c.jal ra, 8"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for CJal {}
impl crate::MemAccess for CJal {}
