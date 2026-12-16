//! x86 机器方言的 [`Bits`]：零 / 符号扩展的寄存器与取数形式、拷贝、立即数物化。
//!
//! 32 位形式的写（结果是 `x86.r32`）清高 32 位：登记成窄寄存器（[`BitsTable::narrow`]），分析按结果类型收紧已知位；
//! 带标志结果的运算（结果 + `!x86.eflags`）也按值结果的类型收紧（[`BitsTable::narrow_multi`]）。
//! 只把结果是虚拟寄存器的 `mov r32, r32`、`movzx`、`movsx`、`movsxd` 当扩展（往物理寄存器搬的不动）；
//! `movzx r32, r8 | r16` 与 `movsx r64, r8 | r16` 的源宽按编码变体选的行（第 1 行 16 位、第 2 行 8 位，没选行的不当扩展）。

use mlirformat::dialects::x86::{self, Gpr, Size};
use mlirformat::SsaCfg;

use super::{Bits, BitsTable, Ext, Known, KnownMap};

pub(super) fn register(t: &mut BitsTable) {
    t.narrow("x86.r32", 32).narrow_multi();
    t.add::<x86::MovRr>().add::<x86::MovRi>().add::<x86::MovzxRr32>().add::<x86::MovzxRm32>();
    t.add::<x86::MovsxRr64>().add::<x86::MovsxRm64>().add::<x86::MovsxdRr>().add::<x86::MovsxdRm>();
}

/// `movzx` / `movsx` 两行（r16、r8）的源宽：按编码变体选的行（行号从 1 数）；没选行为 `None`
fn src_bits(enc: x86::EncVariant) -> Option<u8> {
    match enc.0 & 0x7F {
        1 => Some(16),
        2 => Some(8),
        _ => None,
    }
}

/// 结果是虚拟寄存器
fn virt(g: Gpr) -> bool {
    g.num.is_none()
}

impl<'a> Bits<'a> for x86::MovRr {
    fn known(&self, _ssa: &SsaCfg<'_>, k: &KnownMap) -> Known {
        match self.rd.size {
            Size::Q => k.get(self.src),
            _ => Known::UNKNOWN,
        }
    }

    /// `mov r32, r32`（虚拟寄存器）：低 32 位零扩展
    fn ext(&self) -> Option<Ext> {
        (virt(self.rd) && self.rd.size == Size::D && self.old.is_none()).then_some(Ext { src: self.src, width: 32, signed: false })
    }
}

impl<'a> Bits<'a> for x86::MovRi {
    fn known(&self, _ssa: &SsaCfg<'_>, _k: &KnownMap) -> Known {
        match self.rd.size {
            Size::Q => Known::constant(self.imm as u64),
            Size::D => Known::constant(u64::from(self.imm as u32)),
            _ => Known::UNKNOWN,
        }
    }
}

impl<'a> Bits<'a> for x86::MovzxRr32 {
    fn known(&self, _ssa: &SsaCfg<'_>, _k: &KnownMap) -> Known {
        src_bits(self.enc).map_or(Known::zext(32), Known::zext)
    }

    fn ext(&self) -> Option<Ext> {
        let width = src_bits(self.enc)?;
        virt(self.dst).then_some(Ext { src: self.src1, width, signed: false })
    }
}

impl<'a> Bits<'a> for x86::MovzxRm32 {
    fn known(&self, _ssa: &SsaCfg<'_>, _k: &KnownMap) -> Known {
        Known::zext((self.msize * 8).min(32) as u8)
    }
}

impl<'a> Bits<'a> for x86::MovsxRr64 {
    fn known(&self, _ssa: &SsaCfg<'_>, _k: &KnownMap) -> Known {
        src_bits(self.enc).map_or(Known::UNKNOWN, Known::sext)
    }

    fn ext(&self) -> Option<Ext> {
        let width = src_bits(self.enc)?;
        virt(self.dst).then_some(Ext { src: self.src1, width, signed: true })
    }
}

impl<'a> Bits<'a> for x86::MovsxRm64 {
    fn known(&self, _ssa: &SsaCfg<'_>, _k: &KnownMap) -> Known {
        Known::sext((self.msize * 8).min(64) as u8)
    }
}

impl<'a> Bits<'a> for x86::MovsxdRr {
    fn known(&self, _ssa: &SsaCfg<'_>, _k: &KnownMap) -> Known {
        Known::sext(32)
    }

    fn ext(&self) -> Option<Ext> {
        virt(self.dst).then_some(Ext { src: self.src1, width: 32, signed: true })
    }
}

impl<'a> Bits<'a> for x86::MovsxdRm {
    fn known(&self, _ssa: &SsaCfg<'_>, _k: &KnownMap) -> Known {
        Known::sext(32)
    }
}
