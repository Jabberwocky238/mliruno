//! 标量浮点三源运算一族的共用实现：`fmadd`、`fmsub`、`fnmadd`、`fnmsub`。不是 op。
//!
//! ```text
//! 31    24 23  22 21 20  16 15 14  10 9   5 4   0
//! 00011111  ftype  o1   Rm  o0    Ra    Rn    Rd
//! ```
//!
//! - ftype 同 `fp2src.rs`。(o1, o0)：00 FMADD，01 FMSUB，10 FNMADD，11 FNMSUB。
//! - 四个寄存器同宽，宽度取自结果的类型。
//! - IR 文字：` %n, %m, %a : !aarch64.d<1>, !aarch64.d<2>, !aarch64.d<3> -> !aarch64.d<0>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::common::{IrParts, asm_fpr, fname, fphys, fpr_read, fpr_result, ir_parse, ir_print};
use super::reg::{FpSize, Fpr};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// (o1 << 1) | o0
    pub(super) opcode: u32,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rm: ValueId,
    pub(super) ra: ValueId,
    pub(super) rd: Fpr,
}

const MASK: u32 = 0xFF20_8000;

/// 结果宽度对应的 ftype；不是浮点宽度时报错
fn ftype(rd: Fpr) -> Result<u32, &'static str> {
    rd.size.ftype().ok_or("浮点运算只有 h / s / d 三种宽度")
}

impl Form {
    const fn bits(&self) -> u32 {
        0x1F00_0000 | (self.opcode >> 1) << 21 | (self.opcode & 1) << 15
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        OperationState::default().operand(f.rn).operand(f.rm).operand(f.ra).result(f.rd.into())
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rn, rm, ra] = op.operands() else { return Err(()) };
        let rd = fpr_result(op.result_types())?;
        ftype(rd).map_err(|_| ())?;
        Ok(Fields { rn, rm, ra, rd })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, results, .. } = ir_parse(ssa, p, 3, &[])?;
        let Ok(rd) = fpr_result(&results) else { return p.err("结果必须是 !aarch64.h / s / d") };
        ftype(rd).or_else(|e| p.err(e))?;
        Ok(Fields { rn: operands[0], rm: operands[1], ra: operands[2], rd })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[f.rn, f.rm, f.ra], &[], &[Type::from(f.rd)])
    }

    fn sources(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<(Fpr, Fpr, Fpr), PrintError> {
        let s = f.rd.size;
        Ok((fpr_read(ssa, f.rn, s, self.op)?, fpr_read(ssa, f.rm, s, self.op)?, fpr_read(ssa, f.ra, s, self.op)?))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_fpr(p)?;
        p.expect(",")?;
        let rn = asm_fpr(p)?;
        p.expect(",")?;
        let rm = asm_fpr(p)?;
        p.expect(",")?;
        let ra = asm_fpr(p)?;
        if rd.size != rn.size || rd.size != rm.size || rd.size != ra.size {
            return p.err("寄存器宽度不一致");
        }
        ftype(rd).or_else(|e| p.err(e))?;
        p.end_line()?;
        let n = p.read_reg(ssa, rn.unit(), rn.into());
        let m = p.read_reg(ssa, rm.unit(), rm.into());
        let a = p.read_reg(ssa, ra.unit(), ra.into());
        p.def_reg(Some(rd.unit()));
        Ok(Fields { rn: n, rm: m, ra: a, rd })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let (rn, rm, ra) = self.sources(f, ssa)?;
        Ok(format!("{} {}, {}, {}, {}", self.mnemonic, fname(f.rd, self.op)?, fname(rn, self.op)?, fname(rm, self.op)?, fname(ra, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let size = FpSize::from_ftype(word >> 22);
        let (true, Some(size)) = (word & MASK == self.bits(), size) else {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        };
        p.advance(4);
        let reg = |n: u32| Fpr::new(size, (n & 0x1F) as u8);
        let (rd, rn, rm, ra) = (reg(word), reg(word >> 5), reg(word >> 16), reg(word >> 10));
        let n = p.read_reg(ssa, rn.unit(), rn.into());
        let m = p.read_reg(ssa, rm.unit(), rm.into());
        let a = p.read_reg(ssa, ra.unit(), ra.into());
        p.def_reg(Some(rd.unit()));
        Ok(Fields { rn: n, rm: m, ra: a, rd })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let t = ftype(f.rd).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let (rn, rm, ra) = self.sources(f, ssa)?;
        let word = self.bits() | t << 22 | fphys(rm, self.op)? << 16 | fphys(ra, self.op)? << 10 | fphys(rn, self.op)? << 5 | fphys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
