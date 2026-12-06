//! 双源数据处理一族的共用实现：`udiv`、`sdiv`、`lslv`、`lsrv`、`asrv`、`rorv`。不是 op。
//!
//! ```text
//! 31 30 29 28      21 20  16 15    10 9   5 4   0
//! sf  0  0  11010110    Rm   opcode    Rn    Rd
//! ```
//!
//! - opcode：000010 UDIV，000011 SDIV，001000 LSLV，001001 LSRV，001010 ASRV，001011 RORV。三个寄存器编号 31 都是零寄存器。
//! - 别名：可变移位总是写成 `lsl`/`lsr`/`asr`/`ror`（首选），读入两种写法都接受。
//! - IR 文字：` %n, %m : !aarch64.x<1>, !aarch64.x<2> -> !aarch64.x<0>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{OperationState, Type, ValueId};

use super::common::{IrParts, asm_gpr, gpr_of, gpr_result, ir_parse, ir_print, name, phys, same_width};
use super::reg::{Gpr, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 首选别名（打印用）
    pub(super) alias: Option<&'static str>,
    pub(super) opcode: u32,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rm: ValueId,
    pub(super) rd: Gpr,
}

const MASK: u32 = 0x7FE0_FC00;

impl Form {
    const fn bits(&self) -> u32 {
        0x1AC0_0000 | self.opcode << 10
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        OperationState::default().operand(f.rn).operand(f.rm).result(f.rd.into())
    }

    pub(super) fn try_from(&self, op: &mlircontext::Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rn, rm] = op.operands() else { return Err(()) };
        Ok(Fields {
            rn,
            rm,
            rd: gpr_result(op.result_types(), false)?,
        })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, results, .. } = ir_parse(ssa, p, 2, &[])?;
        let Ok(rd) = gpr_result(&results, false) else {
            return p.err("结果必须是 !aarch64.x / !aarch64.w");
        };
        Ok(Fields { rn: operands[0], rm: operands[1], rd })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[f.rn, f.rm], &[], &[Type::from(f.rd)])
    }

    fn sources(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<(Gpr, Gpr), PrintError> {
        let (rn, rm) = (gpr_of(ssa, f.rn, self.op)?, gpr_of(ssa, f.rm, self.op)?);
        same_width(f.rd, rn, self.op)?;
        same_width(f.rd, rm, self.op)?;
        Ok((rn, rm))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        if m != self.mnemonic && Some(m) != self.alias {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let rn = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let rm = asm_gpr(p, R31::Zr)?;
        if rd.wide != rn.wide || rd.wide != rm.wide {
            return p.err("寄存器位宽不一致");
        }
        p.end_line()?;
        let n = p.read_reg(ssa, rn.unit(R31::Zr), rn.into());
        let mv = p.read_reg(ssa, rm.unit(R31::Zr), rm.into());
        p.def_reg(rd.def_unit(R31::Zr));
        Ok(Fields { rn: n, rm: mv, rd })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let (rn, rm) = self.sources(f, ssa)?;
        let m = self.alias.unwrap_or(self.mnemonic);
        Ok(format!("{m} {}, {}, {}", name(f.rd, R31::Zr, self.op)?, name(rn, R31::Zr, self.op)?, name(rm, R31::Zr, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let wide = word >> 31 != 0;
        let reg = |n: u32| Gpr { wide, num: Some((n & 0x1F) as u8) };
        let (rd, rn, rm) = (reg(word), reg(word >> 5), reg(word >> 16));
        let n = p.read_reg(ssa, rn.unit(R31::Zr), rn.into());
        let mv = p.read_reg(ssa, rm.unit(R31::Zr), rm.into());
        p.def_reg(rd.def_unit(R31::Zr));
        Ok(Fields { rn: n, rm: mv, rd })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let (rn, rm) = self.sources(f, ssa)?;
        let word = (f.rd.wide as u32) << 31 | self.bits() | phys(rm, self.op)? << 16 | phys(rn, self.op)? << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
