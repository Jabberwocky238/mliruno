//! 标量浮点比较一族的共用实现：`fcmp`、`fcmpe`，及与 0.0 比较的形式。不是 op。
//!
//! ```text
//! 31    24 23  22 21 20  16 15  10 9   5 4    0
//! 00011110  ftype  1    Rm  001000   Rn  opcode2
//! ```
//!
//! - ftype 同 `fp2src.rs`。opcode2：00000 FCMP，01000 FCMP 与 0.0（Rm 为 0），10000 FCMPE，11000 FCMPE 与 0.0。
//! - 结果是条件标志 NZCV（`!aarch64.nzcv`）。比较宽度不由结果给出，记在属性 `size`（位数）里。
//! - IR 文字：` %n, %m [size = 64] : !aarch64.d<0>, !aarch64.d<1> -> !aarch64.nzcv`；与 0.0 比较只有 `%n`。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::common::{IrParts, asm_fpr, fname, fphys, fpr_read, int, int_attr, ir_parse, ir_print};
use super::reg::{FpSize, Fpr, NZCV_UNIT, Nzcv};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// `fcmpe`：遇 quiet NaN 也报 Invalid Operation
    pub(super) signal: bool,
    /// 与 0.0 比较
    pub(super) zero: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    /// 与 0.0 比较时不用
    pub(super) rm: ValueId,
    pub(super) size: FpSize,
}

fn ftype(size: FpSize) -> Result<u32, &'static str> {
    size.ftype().ok_or("浮点比较只有 h / s / d 三种宽度")
}

fn size_of(bits: i128) -> Option<FpSize> {
    u32::try_from(bits).ok().and_then(FpSize::from_bits).filter(|s| s.ftype().is_some())
}

impl Form {
    const fn mask(&self) -> u32 {
        if self.zero { 0xFF3F_FC1F } else { 0xFF20_FC1F }
    }

    const fn bits(&self) -> u32 {
        0x1E20_2000 | (self.signal as u32) << 4 | (self.zero as u32) << 3
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (self.mask() as u64, self.bits() as u64)
    }

    fn operands(&self, f: &Fields) -> Vec<ValueId> {
        if self.zero { alloc::vec![f.rn] } else { alloc::vec![f.rn, f.rm] }
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut st = OperationState::default();
        for v in self.operands(f) {
            st = st.operand(v);
        }
        st.attrs.push(int("size", f.size.bits().into()));
        st.result(Nzcv.into())
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let (rn, rm) = match (self.zero, op.operands()) {
            (true, &[rn]) => (rn, ValueId::default()),
            (false, &[rn, rm]) => (rn, rm),
            _ => return Err(()),
        };
        let [t] = op.result_types() else { return Err(()) };
        Nzcv::try_from(t)?;
        let size = size_of(int_attr(op, "size")?.into()).ok_or(())?;
        Ok(Fields { rn, rm, size })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, if self.zero { 1 } else { 2 }, &["size"])?;
        let [t] = results.as_slice() else { return p.err("结果必须是 !aarch64.nzcv") };
        if Nzcv::try_from(t).is_err() {
            return p.err("结果必须是 !aarch64.nzcv");
        }
        let Some(size) = size_of(attrs[0]) else { return p.err("size 只能是 16 / 32 / 64") };
        Ok(Fields { rn: operands[0], rm: operands.get(1).copied().unwrap_or_default(), size })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &self.operands(f), &[("size", f.size.bits().into())], &[Type::from(Nzcv)])
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rn = asm_fpr(p)?;
        ftype(rn.size).or_else(|e| p.err(e))?;
        p.expect(",")?;
        let rm = if self.zero {
            p.expect("#0.0")?;
            None
        } else {
            let rm = asm_fpr(p)?;
            if rm.size != rn.size {
                return p.err("寄存器宽度不一致");
            }
            Some(rm)
        };
        p.end_line()?;
        let n = p.read_reg(ssa, rn.unit(), rn.into());
        let m = rm.map(|rm| p.read_reg(ssa, rm.unit(), rm.into())).unwrap_or_default();
        p.def_reg(Some(NZCV_UNIT));
        Ok(Fields { rn: n, rm: m, size: rn.size })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rn = fname(fpr_read(ssa, f.rn, f.size, self.op)?, self.op)?;
        let rm = if self.zero { String::from("#0.0") } else { fname(fpr_read(ssa, f.rm, f.size, self.op)?, self.op)? };
        Ok(format!("{} {rn}, {rm}", self.mnemonic))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let (true, Some(size)) = (word & self.mask() == self.bits(), FpSize::from_ftype(word >> 22)) else {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        };
        p.advance(4);
        let reg = |n: u32| Fpr::new(size, (n & 0x1F) as u8);
        let rn = reg(word >> 5);
        let n = p.read_reg(ssa, rn.unit(), rn.into());
        let m = if self.zero {
            ValueId::default()
        } else {
            let rm = reg(word >> 16);
            p.read_reg(ssa, rm.unit(), rm.into())
        };
        p.def_reg(Some(NZCV_UNIT));
        Ok(Fields { rn: n, rm: m, size })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let t = ftype(f.size).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rn = fpr_read(ssa, f.rn, f.size, self.op)?;
        let rm = if self.zero { 0 } else { fphys(fpr_read(ssa, f.rm, f.size, self.op)?, self.op)? };
        let word = self.bits() | t << 22 | rm << 16 | fphys(rn, self.op)? << 5;
        Ok(word.to_le_bytes().to_vec())
    }
}
