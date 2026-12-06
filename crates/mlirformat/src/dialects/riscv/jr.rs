//! `riscv.jr`：JR：间接跳转（`jalr zero, offset(rs1)`；`ret` 即 `jr ra`），终结 op。
//!
//! 编码与共用实现见 `link.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Op, Operation, OperationState, Traits, ValueId};

use super::link::{Fields, Form, Kind};
use super::reg::AnyReg;
use super::symbol::Lo12;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// JR：间接跳转
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Jr {
    /// 跳转地址的基址 rs1
    pub rs1: ValueId,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
    /// 隐式读（返回值、调用参数，同 LLVM MIR 的 `implicit $x10`）；汇编不打印
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（物理寄存器：调用返回值、调用破坏的寄存器）；汇编不打印
    pub implicit_defs: Vec<AnyReg>,
}

const FORM: Form = Form { op: "riscv.jr", kind: Kind::Jr, rvc: &[Rvc::Jr] };

impl From<Fields> for Jr {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, offset: f.offset, c: f.c, implicit_uses: f.implicit_uses, implicit_defs: f.implicit_defs }
    }
}

impl Jr {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, offset: self.offset.clone(), c: self.c, implicit_uses: self.implicit_uses.clone(), implicit_defs: self.implicit_defs.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for Jr {
    const NAME: &str = "jr";
    const DIALECT: &str = "riscv";

    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR];

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Jr {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Jr {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Jr {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Jr {
    const MNEMONICS: &'static [&'static str] = &["jr", "ret", "jalr", "c.jr"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Jr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Jr {
    const MATCH: &'static [(u64, u64)] = &[FORM.patterns()[0], Rvc::Jr.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Jr {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, check_rvc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Jr>(&[
            ("ret", 0x0000_8067),
            ("jr a0", 0x0005_0067),
            ("jr 4(a0)", 0x0045_0067),
            ("jr -4(ra)", 0xFFC0_8067),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Jr>(&["jalr ra, 0(a0)"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Jr>(&[
            ("jr a0", &[0x02, 0x85], "jr a0"),
            ("ret", &[0x82, 0x80], "ret"),
            ("c.jr a1", &[0x82, 0x85], "jr a1"),
        ]);
    }
}
