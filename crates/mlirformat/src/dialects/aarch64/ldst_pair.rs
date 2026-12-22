//! 成对访存一族的共用实现：`ldp`/`stp`/`ldpsw` 的偏移、前变址、后变址形式，`ldnp`/`stnp`。不是 op。
//!
//! ```text
//! 31 30 29 27 26 25  23 22 21    15 14   10 9   5 4   0
//!  opc  101  0  mode   L   imm7      Rt2     Rn    Rt
//! ```
//!
//! - opc：00 W（偏移 = imm7 × 4），10 X（× 8），01 LDPSW（取两个字符号扩展到 X，× 4）。L = 1 取数。
//! - mode：000 不分配缓存提示（`ldnp`/`stnp`），001 后变址，010 偏移，011 前变址。
//! - Rn 编号 31 是 SP，Rt / Rt2 编号 31 是零寄存器。取数写 Rt、Rt2；变址形式另把新基址写回 Rn（结果 `wb`）。
//! - 取数的 Rt 与 Rt2 不能相同；变址形式的 Rn 不能与 Rt / Rt2 相同（结果不可预测，汇编时拒绝，同 llvm-mc）。
//! - IR 文字：取数 ` %n [offset = 16] : !aarch64.x<31> -> !aarch64.x<0>, !aarch64.x<1>[, !aarch64.x<31>]`；
//!   存数 ` %t, %t2, %n [offset = -16] wide : .. ->[ !aarch64.x<31>]`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Type, ValueId};

use super::common::{asm_gpr, gpr_read, name, phys};
use super::ldst_imm::{Addr, Variant, asm_addr};
use super::reg::{Gpr, R31};
use crate::{AsmCursor, McCursor, ParseError, PrintError, SsaCfg};

/// 寻址形式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PairMode {
    /// 不分配缓存提示（偏移寻址）
    NoAlloc,
    /// 后变址
    Post,
    /// 偏移
    Offset,
    /// 前变址
    Pre,
}

/// 一族中的一个成员（变体的 `size` 为偏移缩放的 log2）
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) store: bool,
    pub(super) variants: &'static [Variant],
    pub(super) mode: PairMode,
}

/// 各成员共有的字段：`data`/`data2`/`wide` 只有存数用，`rt`/`rt2` 只有取数用，`wb` 只有变址形式用
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) data: ValueId,
    pub(super) data2: ValueId,
    pub(super) rt: Gpr,
    pub(super) rt2: Gpr,
    pub(super) wide: bool,
    pub(super) rn: ValueId,
    pub(super) wb: Gpr,
    pub(super) offset: i64,
}

const MASK: u32 = 0xFFC0_0000;

impl Form {
    const fn writeback(&self) -> bool {
        matches!(self.mode, PairMode::Pre | PairMode::Post)
    }

    const fn bits(&self, v: Variant) -> u32 {
        let m = match self.mode {
            PairMode::NoAlloc => 0,
            PairMode::Post => 1,
            PairMode::Offset => 2,
            PairMode::Pre => 3,
        };
        v.opc << 30 | 0x2800_0000 | m << 23 | (!self.store as u32) << 22
    }

    /// 第 `i` 个变体的判定表项
    pub(super) const fn pattern(&self, i: usize) -> (u64, u64) {
        (MASK as u64, self.bits(self.variants[i]) as u64)
    }

    /// 访存事实：基址 rn；后变址的地址是 rn，其余是 rn + 偏移；两个寄存器合起来的宽度
    pub(super) fn mem_access(&self, f: &Fields) -> alloc::vec::Vec<crate::Access> {
        let size = self.variant(self.width(f)).map_or(crate::AccessSize::Whole, |v| crate::AccessSize::Fixed(Some(2 << v.size)));
        let offset = if matches!(self.mode, PairMode::Post) { 0 } else { f.offset };
        let a = if self.store { crate::Access::write(f.rn, size) } else { crate::Access::read(f.rn, size) };
        alloc::vec![crate::Access { offset, ..a }]
    }

    fn variant(&self, wide: bool) -> Option<Variant> {
        self.variants.iter().copied().find(|v| v.wide == wide)
    }

    const fn width(&self, f: &Fields) -> bool {
        if self.store { f.wide } else { f.rt.wide }
    }

    fn fits(v: Variant, off: i64) -> bool {
        let scale = 1i64 << v.size;
        off % scale == 0 && (-64..=63).contains(&(off / scale))
    }

    fn check(&self, f: &Fields) -> Result<Variant, &'static str> {
        let v = self.variant(self.width(f)).ok_or("该数据类型没有这种位宽")?;
        if !self.store && f.rt.wide != f.rt2.wide {
            return Err("Rt 与 Rt2 位宽不一致");
        }
        if !Self::fits(v, f.offset) {
            return Err("偏移须按访问大小对齐且在 -64..=63 倍之内");
        }
        if self.writeback() && !f.wb.wide {
            return Err("回写的基址必须是 X 寄存器");
        }
        Ok(v)
    }

    /// 字段放得进编码（op 的 `Fits` 约束用）
    pub(super) fn encodable(&self, f: &Fields) -> Result<(), String> {
        self.check(f).map(drop).map_err(String::from)
    }

    /// 读入后登记寄存器：读两个数据（存数）与 Rn，写 Rt、Rt2（取数）与回写的 Rn
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rt: Gpr, rt2: Gpr, rn: Gpr, mut read: impl FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId, mut def: impl FnMut(Option<u32>)) -> Fields {
        let (data, data2) = if self.store {
            (read(ssa, rt.unit(R31::Zr), rt.into()), read(ssa, rt2.unit(R31::Zr), rt2.into()))
        } else {
            (ValueId::default(), ValueId::default())
        };
        let n = read(ssa, rn.unit(R31::Sp), rn.into());
        if !self.store {
            def(rt.def_unit(R31::Zr));
            def(rt2.def_unit(R31::Zr));
        }
        if self.writeback() {
            def(rn.def_unit(R31::Sp));
        }
        let wide = self.store && rt.wide;
        let (rt, rt2) = if self.store { (Gpr::default(), Gpr::default()) } else { (rt, rt2) };
        Fields {
            data,
            data2,
            rt,
            rt2,
            wide,
            rn: n,
            wb: if self.writeback() { rn } else { Gpr::default() },
            offset: 0,
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rt = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let rt2 = asm_gpr(p, R31::Zr)?;
        if rt.wide != rt2.wide {
            return p.err("两个数据寄存器位宽不一致");
        }
        let Some(v) = self.variant(rt.wide) else { return p.err("该数据类型没有这种位宽") };
        p.expect(",")?;
        let (rn, addr) = asm_addr(p)?;
        let offset = match (self.mode, addr) {
            (PairMode::Offset | PairMode::NoAlloc, Addr::Plain(o)) | (PairMode::Pre, Addr::Pre(o)) | (PairMode::Post, Addr::Post(o)) => o,
            _ => return p.err("寻址形式不符"),
        };
        if !Self::fits(v, offset) {
            return p.err("偏移放不下");
        }
        if !self.store && rt.num == rt2.num {
            return p.err("两个目的寄存器相同，结果不可预测");
        }
        if self.writeback() && rn.num != Some(31) && (rn.num == rt.num || rn.num == rt2.num) {
            return p.err("回写的基址同时是数据寄存器，结果不可预测");
        }
        p.end_line()?;
        let mut defs = Vec::new();
        let f = self.regs(ssa, rt, rt2, rn, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { offset, ..f })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let v = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let (rt, rt2) = if self.store {
            (gpr_read(ssa, f.data, v.wide, self.op)?, gpr_read(ssa, f.data2, v.wide, self.op)?)
        } else {
            (f.rt, f.rt2)
        };
        let (t, t2) = (name(rt, R31::Zr, self.op)?, name(rt2, R31::Zr, self.op)?);
        let n = name(gpr_read(ssa, f.rn, true, self.op)?, R31::Sp, self.op)?;
        let off = f.offset;
        let addr = match self.mode {
            PairMode::Offset | PairMode::NoAlloc if off == 0 => format!("[{n}]"),
            PairMode::Offset | PairMode::NoAlloc => format!("[{n}, #{off}]"),
            PairMode::Pre => format!("[{n}, #{off}]!"),
            PairMode::Post => format!("[{n}], #{off}"),
        };
        Ok(format!("{} {t}, {t2}, {addr}", self.mnemonic))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let Some(v) = self.variants.iter().copied().find(|&v| word & MASK == self.bits(v)) else {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        };
        p.advance(4);
        let offset = (i64::from(((word >> 15) & 0x7F) as i32) << 57 >> 57) << v.size;
        let reg = |n: u32| Gpr {
            wide: v.wide,
            num: Some((n & 0x1F) as u8),
        };
        let rn = Gpr {
            wide: true,
            num: Some(((word >> 5) & 0x1F) as u8),
        };
        let mut defs = Vec::new();
        let f = self.regs(ssa, reg(word), reg(word >> 10), rn, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { offset, ..f })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let v = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let (rt, rt2) = if self.store {
            (gpr_read(ssa, f.data, v.wide, self.op)?, gpr_read(ssa, f.data2, v.wide, self.op)?)
        } else {
            (f.rt, f.rt2)
        };
        let rn = gpr_read(ssa, f.rn, true, self.op)?;
        let imm7 = (((f.offset >> v.size) as u32) & 0x7F) << 15;
        let word = self.bits(v) | imm7 | phys(rt2, self.op)? << 10 | phys(rn, self.op)? << 5 | phys(rt, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
