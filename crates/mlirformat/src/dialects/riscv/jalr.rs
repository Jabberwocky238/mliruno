//! `riscv.jalr`：JALR：间接跳转并链接（调用），`jalr rd, offset(rs1)`。
//!
//! 编码与共用实现见 `link.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::link::{Fields, Form, Kind};
use super::reg::{AnyReg, Gpr};
use super::symbol::Lo12;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// JALR：间接跳转并链接
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Jalr {
    /// 基址 rs1
    pub rs1: ValueId,
    /// 链接寄存器（不为 x0）
    pub rd: Gpr,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
    /// 隐式读（返回值、调用参数，同 LLVM MIR 的 `implicit $x10`）；汇编不打印
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（物理寄存器：调用返回值、调用破坏的寄存器）；汇编不打印
    pub implicit_defs: Vec<AnyReg>,
}

const FORM: Form = Form { op: "riscv.jalr", kind: Kind::Jalr, rvc: &[Rvc::Jalr] };

impl From<Fields> for Jalr {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, offset: f.offset, c: f.c, implicit_uses: f.implicit_uses, implicit_defs: f.implicit_defs }
    }
}

impl Jalr {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, offset: self.offset.clone(), c: self.c, implicit_uses: self.implicit_uses.clone(), implicit_defs: self.implicit_defs.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for Jalr {
    const NAME: &str = "jalr";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Jalr {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Jalr {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Jalr {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Jalr {
    const MNEMONICS: &'static [&'static str] = &["jalr", "c.jalr"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Jalr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Jalr {
    const MATCH: &'static [(u64, u64)] = &[FORM.patterns()[0], Rvc::Jalr.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Jalr {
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
        check_asm_mc::<Jalr>(&[
            ("jalr a0", 0x0005_00E7),
            ("jalr 4(a0)", 0x0045_00E7),
            ("jalr t0, a0", 0x0005_02E7),
            ("jalr t0, 8(a0)", 0x0085_02E7),
            ("jalr a0, ra", 0x0000_8567),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Jalr>(&["jalr zero, 0(a0)"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Jalr>(&[
            ("jalr a0", &[0x02, 0x95], "jalr a0"),
            ("jalr t1", &[0x02, 0x93], "jalr t1"),
            ("c.jalr a1", &[0x82, 0x95], "jalr a1"),
        ]);
    }
}
