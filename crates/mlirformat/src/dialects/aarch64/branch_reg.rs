//! 寄存器跳转一族的共用实现：`br`、`blr`、`ret`。不是 op。
//!
//! ```text
//! 1101011 0 0 op:2 11111 000000 Rn 00000     op：00 br，01 blr，10 ret
//! ```
//!
//! - 读 64 位的 Rn；`blr` 写 x30（结果类型 `!aarch64.x<30>`）。`br`、`ret` 是终结 op，没有 successor
//!   （间接跳转的目标不在 CFG 里）。`ret x30` 打印成 `ret`。
//! - IR 文字：` %n : !aarch64.x<1> -> !aarch64.x<30>`（`br` / `ret`：`-> ()`）

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::common::{IrParts, asm_gpr, gpr_read, ir_parse, ir_print, name, phys};
use super::reg::{Gpr, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 0 br，1 blr，2 ret
    pub(super) opc: u32,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
}

const MASK: u32 = 0xFFFF_FC1F;
/// 返回地址寄存器
const LR: Gpr = Gpr::x(30);

impl Form {
    const fn bits(&self) -> u32 {
        0xD61F_0000 | self.opc << 21
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    const fn links(&self) -> bool {
        self.opc == 1
    }

    fn results<'a>(&self) -> Vec<Type<'a>> {
        if self.links() { alloc::vec![LR.into()] } else { Vec::new() }
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let s = OperationState::default().operand(f.rn);
        if self.links() { s.result(LR.into()) } else { s }
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op || !op.successors().is_empty() {
            return Err(());
        }
        let &[rn] = op.operands() else { return Err(()) };
        let ok = match op.result_types() {
            [] => !self.links(),
            [t] => self.links() && Gpr::try_from(t) == Ok(LR),
            _ => false,
        };
        if ok { Ok(Fields { rn }) } else { Err(()) }
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, results, .. } = ir_parse(ssa, p, 1, &[])?;
        let ok = match results.as_slice() {
            [] => !self.links(),
            [t] => self.links() && Gpr::try_from(t) == Ok(LR),
            _ => false,
        };
        if !ok {
            return p.err(if self.links() { "结果必须是 !aarch64.x<30>" } else { "没有结果" });
        }
        Ok(Fields { rn: operands[0] })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[f.rn], &[], &self.results())
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        p.ws();
        let rn = if self.opc == 2 && p.end_line().is_ok() { LR } else { asm_gpr(p, R31::Zr)? };
        if !rn.wide {
            return p.err("跳转地址必须是 x 寄存器");
        }
        p.end_line()?;
        let rn = p.read_reg(ssa, rn.unit(R31::Zr), rn.into());
        if self.links() {
            p.def_reg(Some(30));
        }
        Ok(Fields { rn })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rn = gpr_read(ssa, f.rn, true, self.op)?;
        if self.opc == 2 && rn.num == Some(30) {
            return Ok(String::from("ret"));
        }
        Ok(format!("{} {}", self.mnemonic, name(rn, R31::Zr, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let rn = Gpr { wide: true, num: Some((word >> 5 & 31) as u8) };
        let rn = p.read_reg(ssa, rn.unit(R31::Zr), rn.into());
        if self.links() {
            p.def_reg(Some(30));
        }
        Ok(Fields { rn })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let rn = gpr_read(ssa, f.rn, true, self.op)?;
        Ok((self.bits() | phys(rn, self.op)? << 5).to_le_bytes().to_vec())
    }
}
