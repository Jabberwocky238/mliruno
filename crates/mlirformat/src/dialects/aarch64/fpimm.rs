//! 浮点立即数装入 `fmov <Rd>, #imm` 的实现。不是 op。
//!
//! ```text
//! 31    24 23  22 21 20    13 12  10 9     5 4   0
//! 00011110  ftype  1    imm8   100   00000   Rd
//! ```
//!
//! - ftype 同 `fp2src.rs`。imm8 = `a:b:cd:efgh`，值为 `(-1)^a × (16 + efgh) / 16 × 2^n`，`n = (b:cd ^ 0b100) - 3`，
//!   即 ±(1 + k/16) × 2^n，n ∈ -3..=4（同 ARM 的 VFPExpandImm）。0.0 不在其中（用 `fmov <Rd>, wzr`）。
//! - 汇编按 llvm-mc 打印 8 位小数：`fmov d0, #1.00000000`；读入接受任何正好能表示的十进制写法（`#1.0`、`#-2.5`）。
//! - IR 里存编码 imm8：` [imm8 = 112] : -> !aarch64.d<0>`

use alloc::format;
use mlircontext::StaticSingleAssignment;
use alloc::string::String;
use alloc::vec::Vec;

use super::common::{asm_fpr, fname, fphys};
use super::reg::Fpr;
use crate::{AsmCursor, McCursor, ParseError, PrintError};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rd: Fpr,
    pub(super) imm8: u8,
}

const MASK: u32 = 0xFF20_1FE0;
const BITS: u32 = 0x1E20_1000;

/// imm8 展开成的值（精确）
pub(super) fn expand(imm8: u8) -> f64 {
    let frac = f64::from(16 + u32::from(imm8 & 15));
    let n = i32::from((imm8 >> 4 & 7) ^ 4) - 3;
    let v = if n >= 4 { frac * f64::from(1u32 << (n - 4)) } else { frac / f64::from(1u32 << (4 - n)) };
    if imm8 >> 7 != 0 { -v } else { v }
}

/// 值能否装入：返回 imm8
pub(super) fn encode(v: f64) -> Option<u8> {
    (0..=255u8).find(|&i| expand(i) == v)
}

fn check(f: &Fields) -> Result<u32, &'static str> {
    f.rd.size.ftype().ok_or("浮点寄存器只能是 h / s / d")
}

impl Form {
    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, BITS as u64)
    }

    /// 字段放得进编码（op 的 `Fits` 约束用）
    pub(super) fn encodable(&self, f: &Fields) -> Result<(), String> {
        check(f).map(drop).map_err(String::from)
    }

    pub(super) fn asm_parse<'a>(&self, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_fpr(p)?;
        p.expect(",")?;
        p.expect("#")?;
        let neg = p.eat("-");
        let w = p.word()?;
        if !w.starts_with(|c: char| c.is_ascii_digit()) {
            return p.err("应为浮点数");
        }
        let Ok(v) = w.parse::<f64>() else { return p.err("应为浮点数") };
        let Some(imm8) = encode(if neg { -v } else { v }) else { return p.err("该值不能用 8 位浮点立即数表示") };
        let f = Fields { rd, imm8 };
        check(&f).or_else(|e| p.err(e))?;
        p.end_line()?;
        p.def_reg(Some(rd.unit()));
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, _ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
        Ok(format!("{} {}, #{:.8}", self.mnemonic, fname(f.rd, self.op)?, expand(f.imm8)))
    }

    pub(super) fn mc_parse<'a>(&self, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let (true, Some(size)) = (word & MASK == BITS, super::reg::FpSize::from_ftype(word >> 22)) else {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        };
        p.advance(4);
        let rd = Fpr::new(size, (word & 0x1F) as u8);
        p.def_reg(Some(rd.unit()));
        Ok(Fields { rd, imm8: (word >> 13) as u8 })
    }

    pub(super) fn mc_print(&self, f: &Fields, _ssa: &StaticSingleAssignment<'_>) -> Result<Vec<u8>, PrintError> {
        let t = check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let word = BITS | t << 22 | u32::from(f.imm8) << 13 | fphys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_table() {
        assert_eq!(expand(0x70), 1.0);
        assert_eq!(expand(0x00), 2.0);
        assert_eq!(expand(0x40), 0.125);
        assert_eq!(expand(0x3F), 31.0);
        assert_eq!(expand(0x84), -2.5);
        // 256 个值两两不同，encode 是 expand 的逆
        for i in 0..=255u8 {
            assert_eq!(encode(expand(i)), Some(i));
        }
        assert_eq!(encode(0.0), None);
        assert_eq!(encode(0.1), None);
        assert_eq!(encode(32.0), None);
    }
}
