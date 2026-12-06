//! 标量浮点条件选择 `fcsel` 的实现。不是 op。
//!
//! ```text
//! 31    24 23  22 21 20  16 15  12 11 10 9   5 4   0
//! 00011110  ftype  1    Rm   cond   1  1   Rn    Rd
//! ```
//!
//! - ftype 同 `fp2src.rs`；三个寄存器同宽，宽度取自结果的类型。读条件标志：operand 末尾多一个 `!aarch64.nzcv` 值。
//! - IR 文字：` %n, %m, %f [cond = 0] : !aarch64.d<1>, !aarch64.d<2>, !aarch64.nzcv -> !aarch64.d<0>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::common::{IrParts, asm_cond, asm_fpr, cond_name, fname, fphys, fpr_read, fpr_result, int, int_attr, ir_parse, ir_print, read_nzcv};
use super::reg::{FpSize, Fpr, Nzcv};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rm: ValueId,
    /// 条件标志
    pub(super) flags: ValueId,
    pub(super) rd: Fpr,
    pub(super) cond: u8,
}

const MASK: u32 = 0xFF20_0C00;
const BITS: u32 = 0x1E20_0C00;

fn check(f: &Fields) -> Result<u32, &'static str> {
    if f.cond > 15 {
        return Err("条件无效");
    }
    f.rd.size.ftype().ok_or("浮点运算只有 h / s / d 三种宽度")
}

impl Form {
    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, BITS as u64)
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut st = OperationState::default().operand(f.rn).operand(f.rm).operand(f.flags);
        st.attrs.push(int("cond", f.cond.into()));
        st.result(f.rd.into())
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rn, rm, flags] = op.operands() else { return Err(()) };
        let rd = fpr_result(op.result_types())?;
        let cond = u8::try_from(int_attr(op, "cond")?).map_err(|_| ())?;
        let f = Fields { rn, rm, flags, rd, cond };
        check(&f).map_err(|_| ())?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 3, &["cond"])?;
        let Ok(rd) = fpr_result(&results) else { return p.err("结果必须是 !aarch64.h / s / d") };
        let Ok(cond) = u8::try_from(attrs[0]) else { return p.err("条件无效") };
        let f = Fields { rn: operands[0], rm: operands[1], flags: operands[2], rd, cond };
        check(&f).or_else(|e| p.err(e))?;
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[f.rn, f.rm, f.flags], &[("cond", f.cond.into())], &[Type::from(f.rd)])
    }

    fn sources(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<(Fpr, Fpr), PrintError> {
        Nzcv::try_from(ssa.value_type(f.flags) as &Type<'_>).map_err(|()| PrintError::new(format!("{}: 第三个操作数不是 !aarch64.nzcv", self.op)))?;
        Ok((fpr_read(ssa, f.rn, f.rd.size, self.op)?, fpr_read(ssa, f.rm, f.rd.size, self.op)?))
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
        let cond = asm_cond(p)?;
        if rd.size != rn.size || rd.size != rm.size {
            return p.err("寄存器宽度不一致");
        }
        let mut f = Fields { rd, cond, ..Fields::default() };
        check(&f).or_else(|e| p.err(e))?;
        p.end_line()?;
        f.rn = p.read_reg(ssa, rn.unit(), rn.into());
        f.rm = p.read_reg(ssa, rm.unit(), rm.into());
        f.flags = read_nzcv(ssa, &mut |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(Some(rd.unit()));
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let (rn, rm) = self.sources(f, ssa)?;
        Ok(format!("{} {}, {}, {}, {}", self.mnemonic, fname(f.rd, self.op)?, fname(rn, self.op)?, fname(rm, self.op)?, cond_name(f.cond)))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let (true, Some(size)) = (word & MASK == BITS, FpSize::from_ftype(word >> 22)) else {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        };
        p.advance(4);
        let reg = |n: u32| Fpr::new(size, (n & 0x1F) as u8);
        let (rd, rn, rm) = (reg(word), reg(word >> 5), reg(word >> 16));
        let n = p.read_reg(ssa, rn.unit(), rn.into());
        let m = p.read_reg(ssa, rm.unit(), rm.into());
        let flags = read_nzcv(ssa, &mut |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(Some(rd.unit()));
        Ok(Fields { rn: n, rm: m, flags, rd, cond: (word >> 12 & 15) as u8 })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let t = check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let (rn, rm) = self.sources(f, ssa)?;
        let word = BITS | t << 22 | fphys(rm, self.op)? << 16 | u32::from(f.cond) << 12 | fphys(rn, self.op)? << 5 | fphys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
