//! `aarch64.tail_br`：间接尾调用（同 LLVM AArch64 的 `TCRETURNri` 展开），`br <Xn>`。
//!
//! ```text
//! 1101011 0 0 00 11111 000000 Rn 00000
//! ```
//!
//! - 终结 op：拆掉本函数的栈帧之后跳到 `Xn` 里的地址，被调函数直接返回到本函数的调用者（返回地址已在 x30）。
//! - 跳转寄存器用 x16 / x17（同 LLVM，兼容 BTI：`bti c` 落点接受经 x16 / x17 的 `br`）。
//! - 隐式读：调用参数所在的物理寄存器，以及 x30；没有结果。
//! - 机器码与 `br` 相同；汇编、机器码只打印、不读（编码见 `branch_reg.rs`）。
//! - IR 文字：` %n implicit(%a, %lr) : !aarch64.x<16>, !aarch64.x<0>, !aarch64.x<30> -> ()`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Interners, Op, Operation, StaticSingleAssignment, Traits, ValueId};

use super::branch_reg::{Fields, Form};
use super::implicit::Implicit;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, McCursor, McOut, MCParse, MCPrint, ParseError, Printer, PrintError};

/// 间接尾调用 `br <Xn>`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TailBr {
    /// 跳转地址（x16 / x17）
    pub rn: ValueId,
    /// 隐式读（调用参数所在的物理寄存器、x30）
    pub implicit_uses: Vec<ValueId>,
}

const FORM: Form = Form { op: "aarch64.tail_br", mnemonic: "br", opc: 0 };

impl TailBr {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn }
    }
}

impl Op for TailBr {
    const NAME: &str = "tail_br";
    const DIALECT: &str = "aarch64";
    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR];

    fn to_op(&self, itn: &Interners) -> Operation {
        Implicit::state(FORM.state(&self.fields(), itn), &self.implicit_uses, &[], itn)
    }

    fn from_op(op: &Operation, itn: &Interners) -> Option<Self> {
        if itn.sym_str(op.name()) != FORM.op || !op.successors().is_empty() {
            return None;
        }
        let Implicit { uses, defs } = Implicit::from_op(op, itn, 1, 0)?;
        let &[rn] = op.operand_group(0) else { return None };
        if !defs.is_empty() {
            return None;
        }
        Some(Self { rn, implicit_uses: uses })
    }
}

impl<'a> IRParse<'a> for TailBr {
    fn ir_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let rn = p.value(ssa)?;
        let uses = Implicit::ir_parse_uses(ssa, p)?;
        let all: Vec<ValueId> = core::iter::once(rn).chain(uses.iter().copied()).collect();
        let (_, defs) = Implicit::ir_parse_types(ssa, p, &all, 0)?;
        if !defs.is_empty() {
            return p.err("tail_br 没有结果");
        }
        Ok(Self { rn, implicit_uses: uses })
    }
}

impl IRPrint for TailBr {
    fn ir_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let uses = Implicit::ir_print_uses(&self.implicit_uses, p);
        let types = Implicit::ir_print_types(ssa, &[self.rn], &self.implicit_uses, &[], &[]);
        format!(" {}{uses}{types}", p.value(self.rn))
    }
}

impl<'a> AsmParse<'a> for TailBr {
    /// 不从汇编读（`br` 不是本方言其它 op 的助记符，但读回的 `br` 不知道是不是尾调用）
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("tail_br 不从汇编读")
    }
}

impl AsmPrint for TailBr {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for TailBr {
    /// 不从机器码读（同汇编）
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("tail_br 不从机器码读")
    }
}

impl MCPrint for TailBr {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::Reg;
    use crate::dialects::aarch64::reg::Gpr;
    use mlircontext::ControlFlowGraph;
    use super::*;

    /// `br x16` 的编码（llvm-mc -triple=aarch64 -show-encoding：0xD61F0200）
    #[test]
    fn encoding() {
        let ctx = Context::new();
        let mut cfg = ControlFlowGraph::new(&ctx);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let h_ty = Gpr::x(16).ty(ssa.cfg().interners());
        let rn = ssa.forward(h_ty);
        let mut out = McOut::new();
        TailBr { rn, ..TailBr::default() }.mc_print(&ctx, &ssa, &mut out).unwrap();
        assert_eq!(out.as_bytes(), 0xD61F_0200u32.to_le_bytes());
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for TailBr {}
/// 调用：访存不明（同 `blr`）
impl crate::MemAccess for TailBr {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::call())
    }
}
