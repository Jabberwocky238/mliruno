//! `aarch64.bl`：BL，`bl <symbol>` / `bl #<偏移>`。
//!
//! ```text
//! 100101 imm26
//! ```
//!
//! - 目标是符号时字段先填 0，登记 fixup（`Branch26`，目标为符号），由 mlirtarget 成为重定位（SPEC 6.9）；
//!   反汇编得到的是相对偏移（不知道符号），直接编进字段。
//! - 写 x30（结果类型 `!aarch64.x<30>`）。不是终结 op。
//! - 可带隐式读写（调用参数 / 返回值所在的物理寄存器）：隐式写的类型须为物理寄存器；汇编、机器码不打印，读回得到空。
//! - IR 文字：` @foo : -> !aarch64.x<30>` / ` +8 : -> !aarch64.x<30>`；目标见 `symbol.rs`；
//!   带隐式读写：` @foo implicit(%a) : !aarch64.x<0> -> !aarch64.x<30>, !aarch64.x<0>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::branch::{CALL26, decode_offset, encode_offset, put_rel26};
use super::reg::{DataReg, Lr};
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, PhysRegs};

/// BL
#[mlir::op(
    "aarch64.bl",
    format = "$callee (`implicit` `(` $implicit_uses^ `)`)? attr-dict `:` (type($implicit_uses)^)? `->` type($lr) (`,` type($implicit_defs)^)?",
    traits(ReadsAny, WritesAny, VolatileWrite, PhysRegs(implicit_defs))
)]
#[derive(PartialEq)]
pub struct Bl {
    /// 被调函数
    #[attr]
    pub callee: PcRel,
    /// 隐式读（调用参数所在的物理寄存器）
    pub implicit_uses: Vec<ValueId>,
    /// 返回地址：固定写 x30
    #[dtype]
    pub lr: Lr,
    /// 隐式写（返回值所在的物理寄存器）
    #[dtype]
    pub implicit_defs: Vec<DataReg>,
}

const BITS: u32 = 0x9400_0000;
const MASK: u32 = 0xFC00_0000;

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
        put_rel26(out, BITS, CALL26, &self.callee)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;
    use crate::Target;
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
