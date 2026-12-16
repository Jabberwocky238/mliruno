//! 单源数据处理一族的共用实现：`rbit`、`rev16`、`rev32`、`rev`、`clz`、`cls`。不是 op。
//!
//! ```text
//! 31 30 29 28      21 20   16 15    10 9   5 4   0
//! sf  1  0  11010110  00000   opcode    Rn    Rd
//! ```
//!
//! - opcode：000000 RBIT，000001 REV16，000010 REV32（64 位）/ REV（32 位），000011 REV（64 位），000100 CLZ，000101 CLS。
//!   两个寄存器编号 31 都是零寄存器。
//! - 每个成员给出 32 位、64 位各自的 opcode（没有该位宽形式为 `None`），判定表每个位宽一项。
//! - IR 文字：` %n : !aarch64.x<1> -> !aarch64.x<0>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, OperationState, Type, ValueId};

use super::common::{IrParts, asm_gpr, gpr_read, gpr_result, ir_parse, ir_print, name, phys};
use super::reg::{Gpr, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 32 位形式的 opcode
    pub(super) w: Option<u32>,
    /// 64 位形式的 opcode
    pub(super) x: Option<u32>,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rd: Gpr,
}

/// 含 sf 位：同一 op 在两种位宽下 opcode 可以不同
const MASK: u32 = 0xFFFF_FC00;

impl Form {
    const fn opcode(&self, wide: bool) -> Option<u32> {
        if wide { self.x } else { self.w }
    }

    const fn bits(wide: bool, opcode: u32) -> u32 {
        (wide as u32) << 31 | 0x5AC0_0000 | opcode << 10
    }

    /// 某一位宽的判定表项（该位宽须存在）
    pub(super) const fn pattern(&self, wide: bool) -> (u64, u64) {
        let Some(opcode) = self.opcode(wide) else { panic!("没有该位宽的形式") };
        (MASK as u64, Self::bits(wide, opcode) as u64)
    }

    fn check(&self, rd: Gpr) -> Result<u32, &'static str> {
        self.opcode(rd.wide).ok_or("没有该位宽的形式")
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        OperationState::default().operand(f.rn).result_ty(itn.legacy_ty(&Type::from(f.rd)))
    }

    pub(super) fn from_op(&self, op: &mlircontext::Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rn] = op.operands() else { return Err(()) };
        let rd = gpr_result(op.result_types(), false, itn)?;
        self.check(rd).map_err(|_| ())?;
        Ok(Fields { rn, rd })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, results, .. } = ir_parse(ssa, p, 1, &[])?;
        let Ok(rd) = gpr_result(&results, false, ssa.interners()) else {
            return p.err("结果必须是 !aarch64.x / !aarch64.w");
        };
        if let Err(e) = self.check(rd) {
            return p.err(e);
        }
        Ok(Fields { rn: operands[0], rd })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[f.rn], &[], &[Type::from(f.rd)])
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        if m != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let rn = asm_gpr(p, R31::Zr)?;
        if rd.wide != rn.wide {
            return p.err("寄存器位宽不一致");
        }
        if let Err(e) = self.check(rd) {
            return p.err(e);
        }
        p.end_line()?;
        let n = p.read_reg(ssa, rn.unit(R31::Zr), rn.into());
        p.def_reg(rd.def_unit(R31::Zr));
        Ok(Fields { rn: n, rd })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rn = gpr_read(ssa, f.rn, f.rd.wide, self.op)?;
        self.check(f.rd).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        Ok(format!("{} {}, {}", self.mnemonic, name(f.rd, R31::Zr, self.op)?, name(rn, R31::Zr, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let wide = word >> 31 != 0;
        match self.opcode(wide) {
            Some(o) if word & MASK == Self::bits(wide, o) => {}
            _ => return p.err(format!("不是 {} 的编码", self.mnemonic)),
        }
        p.advance(4);
        let reg = |n: u32| Gpr { wide, num: Some((n & 0x1F) as u8) };
        let (rd, rn) = (reg(word), reg(word >> 5));
        let n = p.read_reg(ssa, rn.unit(R31::Zr), rn.into());
        p.def_reg(rd.def_unit(R31::Zr));
        Ok(Fields { rn: n, rd })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let rn = gpr_read(ssa, f.rn, f.rd.wide, self.op)?;
        let o = self.check(f.rd).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let word = Self::bits(f.rd.wide, o) | phys(rn, self.op)? << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
