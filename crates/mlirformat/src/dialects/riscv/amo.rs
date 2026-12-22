//! 原子访存一族（A 扩展）的共用实现：`lr`、`sc`、`amoswap` … `amomaxu`，各分 `.w` / `.d`。不是 op。
//!
//! ```text
//! 31    27 26 25 24 20 19 15 14  12 11  7 6      0
//!   funct5 aq rl   rs2   rs1  funct3   rd  0101111      funct3：010 w，011 d；lr 的 rs2 为 0
//! ```
//!
//! - 定序位 `aq` / `rl` 是参数（属性，SPEC 6.9）：汇编里写成助记符后缀 `.aq` / `.rl` / `.aqrl`。
//! - 汇编：`lr.w rd, (rs1)`，`sc.w rd, rs2, (rs1)`，`amoadd.d.aqrl rd, rs2, (rs1)`。
//! - IR 文字：` %rs2, %rs1 aq : !riscv.x<12>, !riscv.x<11> -> !riscv.x<10>`（数据在前，地址在后；`lr` 只有地址；
//!   `aq` / `rl` 没有时不写）。

use alloc::format;
use alloc::string::String;

use mlircontext::ValueId;

use super::common::{asm_gpr, gpr_of, name, phys, rd_of, rs1_of, rs2_of};
use super::reg::Gpr;
use crate::{AsmCursor, McCursor, ParseError, PrintError, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    /// 不带定序后缀的助记符（`amoadd.w`）
    pub(super) mnemonic: &'static str,
    pub(super) funct5: u32,
    /// `.d`（funct3 011；否则 `.w`，010）
    pub(super) double: bool,
    /// `lr`：没有数据 rs2
    pub(super) lr: bool,
}

impl Form {
    /// 访存事实（都是原子访问，`ordered`）：`lr` 读、`sc` 写、`amo*` 读改写，地址 `rs1`，4 / 8 字节
    pub(super) fn accesses(&self, rs1: ValueId) -> alloc::vec::Vec<crate::Access> {
        let size = crate::AccessSize::Fixed(Some(if self.double { 8 } else { 4 }));
        let read = crate::Access { ordered: true, ..crate::Access::read(rs1, size.clone()) };
        let write = crate::Access { ordered: true, ..crate::Access::write(rs1, size) };
        match (self.lr, self.funct5) {
            (true, _) => alloc::vec![read],
            // sc 的 funct5 为 00011
            (false, 0b00011) => alloc::vec![write],
            _ => alloc::vec![read, write],
        }
    }
}

/// 定序后缀，下标为 `aq << 1 | rl`
const SUFFIX: [&str; 4] = ["", ".rl", ".aq", ".aqrl"];

impl Form {
    const fn bits(&self) -> u32 {
        self.funct5 << 27 | (if self.double { 3 } else { 2 }) << 12 | 0x2F
    }

    const fn mask(&self) -> u32 {
        0xF800_707F | if self.lr { 0x01F0_0000 } else { 0 }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (self.mask() as u64, self.bits() as u64)
    }

    /// 读一条，给出（rs2，rs1，rd，aq，rl）；`lr` 的 rs2 为默认值
    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<(ValueId, ValueId, Gpr, bool, bool), ParseError> {
        let m = p.word()?;
        let Some(order) = m.strip_prefix(self.mnemonic).and_then(|s| SUFFIX.iter().position(|x| *x == s)) else {
            return p.err(format!("不是 {}", self.mnemonic));
        };
        let rd = asm_gpr(p)?;
        p.expect(",")?;
        let data = if self.lr {
            None
        } else {
            let r = asm_gpr(p)?;
            p.expect(",")?;
            Some(r)
        };
        p.expect("(")?;
        let base = asm_gpr(p)?;
        p.expect(")")?;
        p.end_line()?;
        let rs2 = data.map_or_else(ValueId::default, |r| p.read_reg(ssa, r.unit(), r.into()));
        let rs1 = p.read_reg(ssa, base.unit(), base.into());
        p.def_reg(rd.def_unit());
        Ok((rs2, rs1, rd, order & 2 != 0, order & 1 != 0))
    }

    /// `rs2`：数据，`lr` 为 `None`
    pub(super) fn asm_print(&self, rs2: Option<ValueId>, rs1: ValueId, rd: Gpr, aq: bool, rl: bool, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let suffix = SUFFIX[usize::from(aq) << 1 | usize::from(rl)];
        let base = name(gpr_of(ssa, rs1, self.op)?, self.op)?;
        let rd = name(rd, self.op)?;
        Ok(match rs2 {
            None => format!("{}{suffix} {rd}, ({base})", self.mnemonic),
            Some(v) => format!("{}{suffix} {rd}, {}, ({base})", self.mnemonic, name(gpr_of(ssa, v, self.op)?, self.op)?),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<(ValueId, ValueId, Gpr, bool, bool), ParseError> {
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & self.mask() != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let (rd, base, data) = (rd_of(w), rs1_of(w), rs2_of(w));
        let rs2 = if self.lr { ValueId::default() } else { p.read_reg(ssa, data.unit(), data.into()) };
        let rs1 = p.read_reg(ssa, base.unit(), base.into());
        p.def_reg(rd.def_unit());
        Ok((rs2, rs1, rd, w >> 26 & 1 != 0, w >> 25 & 1 != 0))
    }

    pub(super) fn mc_print(&self, rs2: Option<ValueId>, rs1: ValueId, rd: Gpr, aq: bool, rl: bool, ssa: &SsaCfg<'_>) -> Result<u32, PrintError> {
        let rs2 = rs2.map_or(Ok(0), |v| phys(gpr_of(ssa, v, self.op)?, self.op))?;
        let order = u32::from(aq) << 26 | u32::from(rl) << 25;
        Ok(self.bits() | order | rs2 << 20 | phys(gpr_of(ssa, rs1, self.op)?, self.op)? << 15 | phys(rd, self.op)? << 7)
    }
}
