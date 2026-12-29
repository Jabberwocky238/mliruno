//! `aarch64.tail_b`：尾调用（sibling call，同 LLVM AArch64 的 `TCRETURNdi` 展开），`b <symbol>`。
//!
//! ```text
//! 000101 imm26
//! ```
//!
//! - 终结 op：拆掉本函数的栈帧之后跳到被调函数，被调函数直接返回到本函数的调用者（返回地址已在 x30）。
//! - 目标是符号时字段先填 0，登记 fixup（`Branch26`，ELF 为 `R_AARCH64_JUMP26`）。
//! - 隐式读：调用参数所在的物理寄存器，以及已恢复的 x30；没有结果。
//! - 机器码与块跳转 `b` 相同：反汇编一律读成 `aarch64.b`（这里不登记匹配），汇编只打印、不读。
//! - IR 文字：` @foo implicit(%a, %lr) : !aarch64.x<0>, !aarch64.x<30> -> ()`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Interners, Op, Operation, StaticSingleAssignment, Traits, ValueId};

use super::branch::{BRANCH26, encode_offset};
use super::implicit::Implicit;
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, McCursor, McOut, MCParse, MCPrint, ParseError, Printer, PrintError, Target};

/// 尾调用 `b <symbol>`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TailB {
    pub callee: PcRel,
    /// 隐式读（调用参数所在的物理寄存器、x30）
    pub implicit_uses: Vec<ValueId>,
}

const OP: &str = "aarch64.tail_b";
const BITS: u32 = 0x1400_0000;

impl Op for TailB {
    const NAME: &str = "tail_b";
    const DIALECT: &str = "aarch64";
    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR];

    fn to_op(&self, itn: &Interners) -> Operation {
        let mut s = Operation::new(itn.sym(OP));
        s.set_attrs(self.callee.attrs(itn));
        Implicit::state(s, &self.implicit_uses, &[], itn)
    }

    fn from_op(op: &Operation, itn: &Interners) -> Option<Self> {
        if itn.sym_str(op.name()) != OP || !op.successors().is_empty() {
            return None;
        }
        let Implicit { uses, defs } = Implicit::from_op(op, itn, 0, 0)?;
        if !defs.is_empty() {
            return None;
        }
        let callee = PcRel::from_attrs(op, itn).ok()?;
        Some(Self { callee, implicit_uses: uses })
    }
}

impl<'a> IRParse<'a> for TailB {
    fn ir_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let callee = PcRel::ir_parse(p)?;
        let uses = Implicit::ir_parse_uses(ssa, p)?;
        let (_, defs) = Implicit::ir_parse_types(ssa, p, &uses, 0)?;
        if !defs.is_empty() {
            return p.err("tail_b 没有结果");
        }
        Ok(Self { callee, implicit_uses: uses })
    }
}

impl IRPrint for TailB {
    fn ir_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let uses = Implicit::ir_print_uses(&self.implicit_uses, p);
        let types = Implicit::ir_print_types(ssa, &[], &self.implicit_uses, &[], &[]);
        format!(" {}{uses}{types}", self.callee.ir())
    }
}

impl<'a> AsmParse<'a> for TailB {
    /// 不从汇编读（`b <label>` 归 `aarch64.b`）
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("tail_b 不从汇编读")
    }
}

impl AsmPrint for TailB {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(format!("b {}", self.callee.asm()))
    }
}

impl<'a> MCParse<'a> for TailB {
    /// 不从机器码读（编码同 `aarch64.b`）
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("tail_b 不从机器码读")
    }
}

impl MCPrint for TailB {
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        match &self.callee {
            PcRel::Symbol(s) => {
                out.u32_le(BITS);
                out.fixup(0, BRANCH26, Target::Symbol(s.name.clone()), s.addend);
            }
            PcRel::Offset(o) => out.u32_le(BITS | encode_offset(*o, 26).map_err(|e| PrintError::new(format!("{OP}: {e}")))?),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mlircontext::ControlFlowGraph;

    /// 目标是符号：`b` 的编码、字段为 0，登记 Branch26（ELF 为 JUMP26）
    #[test]
    fn symbol_fixup() {
        use crate::dialects::aarch64::symbol::Symbol;

        let ctx = Context::new();
        let mut cfg = ControlFlowGraph::new(&ctx);
        let ssa = StaticSingleAssignment::new(&mut cfg);
        let mut out = McOut::new();
        TailB { callee: PcRel::Symbol(Symbol { name: "foo".into(), addend: 0 }), ..TailB::default() }.mc_print(&ctx, &ssa, &mut out).unwrap();
        assert_eq!(out.as_bytes(), BITS.to_le_bytes());
        assert_eq!(out.fixups()[0].target, Target::Symbol("foo".into()));
        assert_eq!(out.fixups()[0].kind, BRANCH26);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for TailB {}
/// 调用：访存不明（同 `bl`）
impl crate::MemAccess for TailB {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::call())
    }
}
