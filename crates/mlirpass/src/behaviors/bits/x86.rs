//! x86 机器方言的 [`Bits`]：零 / 符号扩展的寄存器与取数形式、拷贝、立即数物化。
//!
//! 32 位形式的写（结果是 `x86.r32`）清高 32 位，带标志结果的运算（结果 + `!x86.eflags`）也一样：由用到分析的 pass
//! （`x86-ext-elim`）作参数给出，分析按结果类型收紧已知位，这里不重复。
//! 只把结果是虚拟寄存器的 `mov r32, r32`、`movzx`、`movsx`、`movsxd` 当扩展（往物理寄存器搬的不动）；
//! `movzx r32, r8 | r16` 与 `movsx r64, r8 | r16` 的源宽按编码变体选的行（按宽度合并后的绝对行号，见 [`src_bits`]；没选行的不当扩展）。

use mlirformat::dialects::x86::{self, Gpr, Size};
use mlircontext::StaticSingleAssignment;

use super::{Behaviors, Bits, Ext, Known, KnownMap};

pub(super) fn register(b: &mut Behaviors) {
    b.op::<x86::MovRr>().bits();
    b.op::<x86::MovRi>().bits();
    b.op::<x86::MovzxRr>().bits();
    b.op::<x86::MovzxRm>().bits();
    b.op::<x86::MovsxRr>().bits();
    b.op::<x86::MovsxRm>().bits();
    b.op::<x86::MovsxdRr>().bits();
    b.op::<x86::MovsxdRm>().bits();
}

/// `movzx` / `movsx` 寄存器形式的源宽：按编码变体选的行（合并后的绝对行号，从 1 数：1 = r16,r8、2 = r32,r16、3 = r32,r8、
/// 4 = r64,r16、5 = r64,r8）；没选行为 `None`
fn src_bits(enc: x86::EncVariant) -> Option<u8> {
    match enc.0 & 0x7F {
        2 | 4 => Some(16),
        1 | 3 | 5 => Some(8),
        _ => None,
    }
}

/// 结果是虚拟寄存器
fn virt(g: Gpr) -> bool {
    g.num.is_none()
}

/// 写 32 / 64 位（不是部分写，结果的高位由这条指令定）
fn full(w: x86::OpWidth) -> bool {
    matches!(w, x86::OpWidth::W32 | x86::OpWidth::W64)
}

impl<'a> Bits<'a> for x86::MovRr {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, k: &KnownMap) -> Known {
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
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        match self.rd.size {
            Size::Q => Known::constant(self.imm as u64),
            Size::D => Known::constant(u64::from(self.imm as u32)),
            _ => Known::UNKNOWN,
        }
    }
}

impl<'a> Bits<'a> for x86::MovzxRr {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        if !full(self.width) {
            return Known::UNKNOWN;
        }
        src_bits(self.enc).map_or(Known::zext(32), Known::zext)
    }

    /// `movzx r32, r8 | r16`（虚拟寄存器）
    fn ext(&self) -> Option<Ext> {
        let width = src_bits(self.enc)?;
        (self.width == x86::OpWidth::W32 && virt(self.dst)).then_some(Ext { src: self.src2, width, signed: false })
    }
}

impl<'a> Bits<'a> for x86::MovzxRm {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        if !full(self.width) {
            return Known::UNKNOWN;
        }
        Known::zext((self.msize * 8).min(32) as u8)
    }
}

impl<'a> Bits<'a> for x86::MovsxRr {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        if self.width != x86::OpWidth::W64 {
            return Known::UNKNOWN;
        }
        src_bits(self.enc).map_or(Known::UNKNOWN, Known::sext)
    }

    /// `movsx r64, r8 | r16`（虚拟寄存器）
    fn ext(&self) -> Option<Ext> {
        let width = src_bits(self.enc)?;
        (self.width == x86::OpWidth::W64 && virt(self.dst)).then_some(Ext { src: self.src2, width, signed: true })
    }
}

impl<'a> Bits<'a> for x86::MovsxRm {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        if self.width != x86::OpWidth::W64 {
            return Known::UNKNOWN;
        }
        Known::sext((self.msize * 8).min(64) as u8)
    }
}

impl<'a> Bits<'a> for x86::MovsxdRr {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        Known::sext(32)
    }

    fn ext(&self) -> Option<Ext> {
        virt(self.dst).then_some(Ext { src: self.src1, width: 32, signed: true })
    }
}

impl<'a> Bits<'a> for x86::MovsxdRm {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        Known::sext(32)
    }
}
