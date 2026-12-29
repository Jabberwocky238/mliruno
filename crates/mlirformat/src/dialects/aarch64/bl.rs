//! `aarch64.bl`：BL，`bl <symbol>` / `bl #<偏移>`。
//!
//! ```text
//! 100101 imm26
//! ```
//!
//! - 目标是符号时字段先填 0，登记 fixup（`Branch26`，目标为符号），由 mlirtarget 成为重定位（SPEC 6.9）；
//!   反汇编得到的是相对偏移（不知道符号），直接编进字段。
//! - 写 x30（结果类型 `!aarch64.x<30>`）。不是终结 op。
//! - 可带隐式读写（调用参数 / 返回值所在的物理寄存器），见 `implicit.rs`。
//! - IR 文字：` @foo : -> !aarch64.x<30>` / ` +8 : -> !aarch64.x<30>`；目标见 `symbol.rs`；
//!   带隐式读写：` @foo implicit(%a) : !aarch64.x<0> -> !aarch64.x<30>, !aarch64.x<0>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Interners, Op, Operation, StaticSingleAssignment, ValueId};

use super::branch::{CALL26, decode_offset, encode_offset};
use super::implicit::Implicit;
use super::reg::{DataReg, Gpr};
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, McCursor, McOut, MCParse, MCPrint, ParseError, Printer, PrintError, Reg, Target};

/// BL
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bl {
    pub callee: PcRel,
    /// 隐式读（调用参数所在的物理寄存器）
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（返回值所在的物理寄存器）
    pub implicit_defs: Vec<DataReg>,
}

const OP: &str = "aarch64.bl";
const BITS: u32 = 0x9400_0000;
const MASK: u32 = 0xFC00_0000;
/// 返回地址寄存器
const LR: Gpr = Gpr::x(30);

impl Op for Bl {
    const NAME: &str = "bl";
    const DIALECT: &str = "aarch64";

    fn to_op(&self, itn: &Interners) -> Operation {
        let s = {
            let mut s = Operation::new(itn.sym(OP));
            s.set_attrs(self.callee.attrs(itn));
            s.with_result(LR.ty(itn))
        };
        Implicit::state(s, &self.implicit_uses, &self.implicit_defs, itn)
    }

    fn from_op(op: &Operation, itn: &Interners) -> Option<Self> {
        if itn.sym_str(op.name()) != OP || !op.successors().is_empty() {
            return None;
        }
        let Implicit { uses, defs } = Implicit::from_op(op, itn, 0, 1)?;
        if op.result_types().first().map(|&t| Gpr::from_type(itn, t)) != Some(Ok(LR)) || op.result_type_group(0).len() != 1 {
            return None;
        }
        let callee = PcRel::from_attrs(op, itn).ok()?;
        Some(Self { callee, implicit_uses: uses, implicit_defs: defs })
    }
}

impl<'a> IRParse<'a> for Bl {
    fn ir_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let callee = PcRel::ir_parse(p)?;
        let uses = Implicit::ir_parse_uses(ssa, p)?;
        let (fixed, defs) = Implicit::ir_parse_types(ssa, p, &uses, 1)?;
        if Gpr::from_type(ssa.cfg().interners(), fixed[0]) != Ok(LR) {
            return p.err("第一个结果必须是 !aarch64.x<30>");
        }
        Ok(Self { callee, implicit_uses: uses, implicit_defs: defs })
    }
}

impl IRPrint for Bl {
    fn ir_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let uses = Implicit::ir_print_uses(&self.implicit_uses, p);
        let types = Implicit::ir_print_types(ssa, &[], &self.implicit_uses, &[LR], &self.implicit_defs);
        format!(" {}{uses}{types}", self.callee.ir())
    }
}

impl<'a> AsmParse<'a> for Bl {
    const MNEMONICS: &'static [&'static str] = &["bl"];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        if p.word()? != "bl" {
            return p.err("不是 bl");
        }
        let callee = PcRel::asm_parse(p)?;
        if let PcRel::Offset(o) = callee {
            encode_offset(o, 26).or_else(|e| p.err(e))?;
        }
        p.end_line()?;
        p.def_reg(Some(30));
        Ok(Self { callee, ..Self::default() })
    }
}

impl AsmPrint for Bl {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(format!("bl {}", self.callee.asm()))
    }
}

impl<'a> MCParse<'a> for Bl {
    const MATCH: &'static [(u64, u64)] = &[(MASK as u64, BITS as u64)];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != BITS {
            return p.err("不是 bl 的编码");
        }
        p.advance(4);
        p.def_reg(Some(30));
        Ok(Self { callee: PcRel::Offset(decode_offset(word & 0x03FF_FFFF, 26)), ..Self::default() })
    }
}

impl MCPrint for Bl {
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        match &self.callee {
            PcRel::Symbol(s) => {
                out.u32_le(BITS);
                out.fixup(0, CALL26, Target::Symbol(s.name.clone()), s.addend);
            }
            PcRel::Offset(o) => out.u32_le(BITS | encode_offset(*o, 26).map_err(|e| PrintError::new(format!("{OP}: {e}")))?),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;
    use mlircontext::ControlFlowGraph;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Bl>(&[("bl #8", 0x9400_0002), ("bl #-4", 0x97FF_FFFF), ("bl #134217724", 0x95FF_FFFF)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Bl>(&["bl #6", "bl #134217728", "bl x0, foo"]);
    }

    /// 目标是符号：字段为 0，登记一条 fixup
    #[test]
    fn symbol_fixup() {
        use crate::dialects::aarch64::symbol::Symbol;

        let ctx = Context::new();
        let mut cfg = ControlFlowGraph::new(&ctx);
        let ssa = StaticSingleAssignment::new(&mut cfg);
        let mut out = McOut::new();
        Bl { callee: PcRel::Symbol(Symbol { name: "foo".into(), addend: 0 }), ..Bl::default() }.mc_print(&ctx, &ssa, &mut out).unwrap();
        assert_eq!(out.as_bytes(), BITS.to_le_bytes());
        assert_eq!(out.fixups()[0].target, Target::Symbol("foo".into()));
        assert_eq!(out.fixups()[0].kind, CALL26);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Bl {}
impl crate::MemAccess for Bl {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::call())
    }
}
