//! `aarch64.landing_pad`：落地块的入口标记（伪 op，0 字节，汇编里不出现）。展开器跳到这里时异常对象指针在 x0、
//! 选择子在 x1（`__builtin_eh_return_data_regno(0 / 1)`）：寄存器分配里它们是 [`Invoke`](super::Invoke) 的隐式写
//! （同一对寄存器），落地块从那里取，块开头的搬运不会先把它们改掉。
//!
//! 只出现在 [`Invoke`](super::Invoke) 的 `unwind` 块开头。目标文件的调用点表取它所在块的偏移作落地点，
//! 函数的 personality（`personality`）与这个落地点要不要捕获（`catch_all`：`catch null`，Rust 的 `catch_unwind`；否则只是清理）
//! 也记在这里（`llvm.func` 换成 `func.func` 后就没有了）。
//! - IR 文字：` @rust_eh_personality`；捕获时为 ` @rust_eh_personality catch`

use alloc::boxed::Box;
use alloc::string::String;

use mlircontext::{Attr, AttrData, Context, Interners, Op, Operation, StaticSingleAssignment};

use super::symbol::Symbol;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, McCursor, McOut, MCParse, MCPrint, ParseError, Printer, PrintError};

/// 落地块的入口
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LandingPad {
    /// 函数的 personality 例程
    pub personality: String,
    /// 捕获一切（`catch null`）；否则只是清理
    pub catch_all: bool,
}

const OP: &str = "aarch64.landing_pad";

impl Op for LandingPad {
    const NAME: &str = "landing_pad";
    const DIALECT: &str = "aarch64";

    fn to_op(&self, itn: &Interners) -> Operation {
        let personality = itn.attr(AttrData::SymbolRef(Box::from([itn.sym(&self.personality)])));
        let s = Operation::new(itn.sym(OP)).with_attr(itn.sym("personality"), personality);
        if self.catch_all { s.with_attr(itn.sym("catch_all"), Attr::UNIT) } else { s }
    }

    fn from_op(op: &Operation, itn: &Interners) -> Option<Self> {
        if itn.sym_str(op.name()) != OP || !op.operands().is_empty() || !op.successors().is_empty() || !op.result_types().is_empty() {
            return None;
        }
        let AttrData::SymbolRef(s) = itn.attr_data(op.attr(itn, "personality")?) else { return None };
        let [name] = **s else { return None };
        Some(Self { personality: String::from(itn.sym_str(name)), catch_all: op.attr(itn, "catch_all").is_some() })
    }
}

impl<'a> IRParse<'a> for LandingPad {
    fn ir_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let personality = Symbol::ir_parse(p)?.name;
        let catch_all = p.eat_kw("catch");
        Ok(Self { personality, catch_all })
    }
}

impl IRPrint for LandingPad {
    fn ir_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &Printer<'_>) -> String {
        let catch = if self.catch_all { " catch" } else { "" };
        alloc::format!(" {}{catch}", Symbol { name: self.personality.clone(), addend: 0 }.ir())
    }
}

impl<'a> AsmParse<'a> for LandingPad {
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("aarch64.landing_pad 不出现在汇编里")
    }
}

impl AsmPrint for LandingPad {
    /// 汇编里不出现
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(String::new())
    }
}

impl<'a> MCParse<'a> for LandingPad {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("aarch64.landing_pad 没有编码")
    }
}

impl MCPrint for LandingPad {
    /// 0 字节
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _out: &mut McOut) -> Result<(), PrintError> {
        Ok(())
    }
}

impl crate::IRVerify for LandingPad {}

impl crate::MemAccess for LandingPad {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::volatile_write())
    }
}
