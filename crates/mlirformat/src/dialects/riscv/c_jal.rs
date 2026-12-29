//! `riscv.c_jal`：C.JAL（C 扩展，只在 RV32）：压缩的跳转并链接（调用），`c.jal foo`，链接寄存器为 ra，±2KB。
//! 注册了它，`jal ra, ..` 就编成 16 位。
//!
//! 编码与共用实现见 `link.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::link::{Fields, Form, Kind};
use super::reg::{AnyReg, Gpr, Ra};
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// C.JAL：跳转并链接（结果是 ra）
#[mlir::op(
    "riscv.c_jal",
    format = "$target (`implicit` `(` $implicit_uses^ `)`)? attr-dict `:` (type($implicit_uses)^)? `->` type($ra) (`,` type($implicit_defs)^)?",
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct CJal {
    /// 目标：符号或已知偏移（±2KB）
    pub target: PcRel,
    /// 隐式读（返回值、调用参数，同 LLVM MIR 的 `implicit $x10`）；汇编不打印
    pub implicit_uses: Vec<ValueId>,
    /// 返回地址：固定写 ra
    #[dtype]
    pub ra: Ra,
    /// 隐式写（物理寄存器：调用返回值、调用破坏的寄存器）；汇编不打印
    #[dtype]
    pub implicit_defs: Vec<AnyReg>,
}

const FORM: Form = Form { op: "riscv.c_jal", kind: Kind::CJal };

impl From<Fields> for CJal {
    fn from(f: Fields) -> Self {
        Self { target: f.target, implicit_uses: f.implicit_uses, implicit_defs: f.implicit_defs, ..Self::default() }
    }
}

impl CJal {
    fn fields(&self) -> Fields {
        Fields { rd: Gpr::RA, target: self.target.clone(), implicit_uses: self.implicit_uses.clone(), implicit_defs: self.implicit_defs.clone(), ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for CJal {
    const MNEMONICS: &'static [&'static str] = &["c.jal"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CJal {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for CJal {
    const MATCH: &'static [(u64, u64)] = FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CJal {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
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