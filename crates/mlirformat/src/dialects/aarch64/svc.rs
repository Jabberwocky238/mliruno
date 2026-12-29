//! `aarch64.svc`：SVC，`svc #imm16`。
//!
//! 系统调用读写哪些寄存器由调用约定定（Linux：x8 与 x0..x5 读、x0 写），指令本身不说：内联汇编按约束补上隐式读写
//! （同 `bl` 的 `implicit.rs`，`ret` 的写法），寄存器分配据此保留参数、取回结果。汇编与机器码不打印，读回得到空。

use alloc::string::String;

use alloc::vec::Vec;

use mlircontext::{Context, StaticSingleAssignment, Ty, ValueId};

use super::system::{Fields, Form};
use super::system::Kind;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// SVC
#[mlir::op(
    "aarch64.svc",
    format = "$imm (`implicit` `(` $implicit^ `)`)? attr-dict (`:` type($implicit)^)? (`->` type($defs)^)?",
    mcfmt = "11010100 000 imm:16 000 01",
    traits(ReadsAny, WritesAny, VolatileWrite)
)]
#[derive(PartialEq)]
pub struct Svc {
    /// 16 位立即数
    pub imm: u16,
    /// 隐式读（系统调用号与参数所在的物理寄存器）
    pub implicit: Vec<ValueId>,
    /// 隐式写（返回值所在的物理寄存器；类型是物理寄存器）
    pub defs: Vec<Ty>,
}

const FORM: Form = Form { op: "aarch64.svc", mnemonic: "svc", kind: Kind::Exception(0xD400_0001) };

impl From<Fields> for Svc {
    fn from(f: Fields) -> Self {
        Self { imm: f.imm, ..Self::default() }
    }
}

impl Svc {
    fn fields(&self) -> Fields {
        Fields { imm: self.imm }
    }
}

impl<'a> AsmParse<'a> for Svc {
    const MNEMONICS: &'static [&'static str] = &["svc"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Svc {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Svc>(&[
            ("svc #0", 0xD400_0001),
            ("svc #0xffff", 0xD41F_FFE1),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Svc>(&["svc #65536", "svc"]);
    }
}
