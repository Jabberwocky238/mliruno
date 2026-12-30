//! aarch64 机器方言的 [`Bits`]：取数的零 / 符号扩展、常量物化、位域、立即数 `and`、条件选择；
//! 存数只读数据的低位、扩展只读源的低位、低位只依赖低位的运算（加减乘、逻辑运算），以及 `w` 形式的运算只读操作数的低 32 位。

use mlirformat::dialects::aarch64::{self, DataKind, DataReg, Gpr};
use mlircontext::StaticSingleAssignment;
use mlircontext::ValueId;

use super::{Bits, BitsTable, Ext, Known, KnownMap};

pub(super) fn register(t: &mut BitsTable) {
    t.narrow("aarch64.w", 32);
    t.add::<aarch64::Ubfm>().add::<aarch64::Sbfm>().add::<aarch64::Movz>().add::<aarch64::Movn>().add::<aarch64::Movk>().add::<aarch64::AndImm>();
    t.add::<aarch64::Ldrb>().add::<aarch64::LdrbReg>().add::<aarch64::Ldrh>().add::<aarch64::LdrhReg>().add::<aarch64::Ldrsb>().add::<aarch64::LdrsbReg>();
    t.add::<aarch64::LdarB>().add::<aarch64::LdarH>();
    t.add::<aarch64::Ldrsh>().add::<aarch64::LdrshReg>().add::<aarch64::Ldrsw>().add::<aarch64::LdrswReg>();
    t.add::<aarch64::Csel>().add::<aarch64::Csinc>().add::<aarch64::AndShift>().add::<aarch64::OrrShift>().add::<aarch64::EorShift>();
    t.add::<aarch64::AddShift>().add::<aarch64::SubShift>().add::<aarch64::AddImm>().add::<aarch64::SubImm>().add::<aarch64::Madd>().add::<aarch64::Msub>();
    t.add::<aarch64::Lsrv>().add::<aarch64::Lslv>().add::<aarch64::Asrv>().add::<aarch64::Udiv>().add::<aarch64::Sdiv>();
    t.add::<aarch64::SubsImm>().add::<aarch64::SubsShift>().add::<aarch64::AddsImm>().add::<aarch64::AddsShift>();
    t.add::<aarch64::Strb>().add::<aarch64::Strh>().add::<aarch64::Str>().add::<aarch64::StrbReg>().add::<aarch64::StrhReg>().add::<aarch64::StrReg>();
}

/// 立即数的有效位数
fn bits(m: u64) -> u8 {
    (64 - m.leading_zeros()) as u8
}

/// `w` 形式的运算只读操作数的低 32 位
fn w_cap(rd: Gpr, d: u8) -> u8 {
    if rd.wide { d } else { d.min(32) }
}

/// 第二个操作数左移 `amount` 位的运算（`shift` 为 0 是 lsl）：结果要低 `r` 位时 `v` 要低几位
fn shifted(rn: ValueId, rm: ValueId, shift: u8, amount: u8, v: ValueId, r: u8) -> u8 {
    let for_rm = if shift == 0 { r.saturating_sub(amount) } else { 64 };
    match (rn == v, rm == v) {
        (true, true) => r.max(for_rm),
        (true, false) => r,
        _ => for_rm,
    }
}

fn wide_gpr(d: &DataReg) -> Option<bool> {
    match d {
        DataReg::Gpr(g) => Some(g.wide),
        _ => None,
    }
}

impl<'a> Bits<'a> for aarch64::Ubfm {
    fn ext(&self) -> Option<Ext> {
        (self.immr == 0 && self.imms < 63).then_some(Ext { src: self.rn, width: self.imms + 1, signed: false })
    }

    fn known(&self, _ssa: &StaticSingleAssignment<'_>, k: &KnownMap) -> Known {
        let src = k.get(self.rn).zero;
        if self.imms == 63 {
            // `lsr #immr`
            Known::zext(src.saturating_sub(self.immr))
        } else if self.imms >= self.immr {
            // `ubfx`：取 immr..=imms 位放到最低
            Known::zext((self.imms - self.immr + 1).min(src.saturating_sub(self.immr)))
        } else {
            // `ubfiz` / `lsl`：低 imms + 1 位左移 64 - immr 位
            Known::zext((src.min(self.imms + 1) + (64 - self.immr)).min(64))
        }
    }

    fn demand(&self, _v: ValueId, _r: u8) -> u8 {
        match self.ext() {
            Some(e) => e.width,
            None => w_cap(self.rd, 64),
        }
    }
}

impl<'a> Bits<'a> for aarch64::Sbfm {
    fn ext(&self) -> Option<Ext> {
        (self.immr == 0 && self.imms < 63).then_some(Ext { src: self.rn, width: self.imms + 1, signed: true })
    }

    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        self.ext().map_or(Known::UNKNOWN, |e| Known::sext(e.width))
    }

    fn demand(&self, _v: ValueId, _r: u8) -> u8 {
        self.ext().map_or(w_cap(self.rd, 64), |e| e.width)
    }
}

impl<'a> Bits<'a> for aarch64::Movz {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        self.constant(None).map_or(Known::UNKNOWN, Known::constant)
    }

    fn constant(&self, _prev: Option<u64>) -> Option<u64> {
        let v = u64::from(self.imm16) << (16 * u32::from(self.hw));
        Some(if self.rd.wide { v } else { v & 0xffff_ffff })
    }
}

impl<'a> Bits<'a> for aarch64::Movn {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        self.constant(None).map_or(Known::UNKNOWN, Known::constant)
    }

    fn constant(&self, _prev: Option<u64>) -> Option<u64> {
        let v = !(u64::from(self.imm16) << (16 * u32::from(self.hw)));
        Some(if self.rd.wide { v } else { v & 0xffff_ffff })
    }
}

impl<'a> Bits<'a> for aarch64::Movk {
    fn constant_input(&self) -> Option<ValueId> {
        Some(self.rd_in)
    }

    fn constant(&self, prev: Option<u64>) -> Option<u64> {
        let sh = 16 * u32::from(self.hw);
        let v = (prev? & !(0xffff_u64 << sh)) | (u64::from(self.imm16) << sh);
        Some(if self.rd.wide { v } else { v & 0xffff_ffff })
    }
}

impl<'a> Bits<'a> for aarch64::AndImm {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        Known::zext(bits(self.imm))
    }

    fn demand(&self, _v: ValueId, r: u8) -> u8 {
        w_cap(self.rd, bits(self.imm).min(r))
    }
}

impl<'a> Bits<'a> for aarch64::Ldrb {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        Known::zext(8)
    }
}

impl<'a> Bits<'a> for aarch64::LdarB {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        Known::zext(8)
    }
}

impl<'a> Bits<'a> for aarch64::LdarH {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        Known::zext(16)
    }
}

impl<'a> Bits<'a> for aarch64::LdrbReg {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        Known::zext(8)
    }
}

impl<'a> Bits<'a> for aarch64::Ldrh {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        Known::zext(16)
    }
}

impl<'a> Bits<'a> for aarch64::LdrhReg {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        Known::zext(16)
    }
}

impl<'a> Bits<'a> for aarch64::Ldrsb {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        if wide_gpr(&self.rt) == Some(true) { Known::sext(8) } else { Known::UNKNOWN }
    }
}

impl<'a> Bits<'a> for aarch64::LdrsbReg {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        if wide_gpr(&self.rt) == Some(true) { Known::sext(8) } else { Known::UNKNOWN }
    }
}

impl<'a> Bits<'a> for aarch64::Ldrsh {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        if wide_gpr(&self.rt) == Some(true) { Known::sext(16) } else { Known::UNKNOWN }
    }
}

impl<'a> Bits<'a> for aarch64::LdrshReg {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        if wide_gpr(&self.rt) == Some(true) { Known::sext(16) } else { Known::UNKNOWN }
    }
}

impl<'a> Bits<'a> for aarch64::Ldrsw {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        Known::sext(32)
    }
}

impl<'a> Bits<'a> for aarch64::LdrswReg {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        Known::sext(32)
    }
}

impl<'a> Bits<'a> for aarch64::Csel {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, k: &KnownMap) -> Known {
        k.get(self.rn).join(k.get(self.rm))
    }

    fn demand(&self, v: ValueId, r: u8) -> u8 {
        if v == self.rn || v == self.rm { w_cap(self.rd, r) } else { 64 }
    }
}

impl<'a> Bits<'a> for aarch64::Csinc {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, k: &KnownMap) -> Known {
        // cond ? rn : rm + 1（`cset` 是两边都为零寄存器）
        let (a, b) = (k.get(self.rn), k.get(self.rm));
        if b.zero < 63 { Known::zext(a.zero.max(b.zero + 1)) } else { Known::UNKNOWN }
    }

    fn demand(&self, v: ValueId, r: u8) -> u8 {
        if v == self.rn || v == self.rm { w_cap(self.rd, r) } else { 64 }
    }
}

impl<'a> Bits<'a> for aarch64::AndShift {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, k: &KnownMap) -> Known {
        if self.amount == 0 { Known::zext(k.get(self.rn).zero.min(k.get(self.rm).zero)) } else { Known::UNKNOWN }
    }

    fn demand(&self, v: ValueId, r: u8) -> u8 {
        w_cap(self.rd, shifted(self.rn, self.rm, self.shift, self.amount, v, r))
    }
}

impl<'a> Bits<'a> for aarch64::OrrShift {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, k: &KnownMap) -> Known {
        if self.amount == 0 { Known::zext(k.get(self.rn).zero.max(k.get(self.rm).zero)) } else { Known::UNKNOWN }
    }

    fn demand(&self, v: ValueId, r: u8) -> u8 {
        w_cap(self.rd, shifted(self.rn, self.rm, self.shift, self.amount, v, r))
    }
}

impl<'a> Bits<'a> for aarch64::EorShift {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, k: &KnownMap) -> Known {
        if self.amount == 0 { Known::zext(k.get(self.rn).zero.max(k.get(self.rm).zero)) } else { Known::UNKNOWN }
    }

    fn demand(&self, v: ValueId, r: u8) -> u8 {
        w_cap(self.rd, shifted(self.rn, self.rm, self.shift, self.amount, v, r))
    }
}

impl<'a> Bits<'a> for aarch64::AddShift {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, k: &KnownMap) -> Known {
        // 进位最多多一位
        if self.amount == 0 { Known::zext((k.get(self.rn).zero.max(k.get(self.rm).zero) + 1).min(64)) } else { Known::UNKNOWN }
    }

    fn demand(&self, v: ValueId, r: u8) -> u8 {
        w_cap(self.rd, shifted(self.rn, self.rm, self.shift, self.amount, v, r))
    }
}

impl<'a> Bits<'a> for aarch64::SubShift {
    fn demand(&self, v: ValueId, r: u8) -> u8 {
        w_cap(self.rd, shifted(self.rn, self.rm, self.shift, self.amount, v, r))
    }
}

impl<'a> Bits<'a> for aarch64::AddImm {
    fn demand(&self, _v: ValueId, r: u8) -> u8 {
        w_cap(self.rd, r)
    }
}

impl<'a> Bits<'a> for aarch64::SubImm {
    fn demand(&self, _v: ValueId, r: u8) -> u8 {
        w_cap(self.rd, r)
    }
}

impl<'a> Bits<'a> for aarch64::Madd {
    fn demand(&self, _v: ValueId, r: u8) -> u8 {
        w_cap(self.rd, r)
    }
}

impl<'a> Bits<'a> for aarch64::Msub {
    fn demand(&self, _v: ValueId, r: u8) -> u8 {
        w_cap(self.rd, r)
    }
}

impl<'a> Bits<'a> for aarch64::Lsrv {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, k: &KnownMap) -> Known {
        Known::zext(k.get(self.rn).zero)
    }

    fn demand(&self, _v: ValueId, _r: u8) -> u8 {
        w_cap(self.rd, 64)
    }
}

impl<'a> Bits<'a> for aarch64::Lslv {
    fn demand(&self, _v: ValueId, _r: u8) -> u8 {
        w_cap(self.rd, 64)
    }
}

impl<'a> Bits<'a> for aarch64::Asrv {
    fn demand(&self, _v: ValueId, _r: u8) -> u8 {
        w_cap(self.rd, 64)
    }
}

impl<'a> Bits<'a> for aarch64::Udiv {
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, k: &KnownMap) -> Known {
        Known::zext(k.get(self.rn).zero)
    }

    fn demand(&self, _v: ValueId, _r: u8) -> u8 {
        w_cap(self.rd, 64)
    }
}

impl<'a> Bits<'a> for aarch64::Sdiv {
    fn demand(&self, _v: ValueId, _r: u8) -> u8 {
        w_cap(self.rd, 64)
    }
}

/// 比较（`cmp w`）：`w` 形式只读低 32 位
impl<'a> Bits<'a> for aarch64::SubsImm {
    fn demand(&self, _v: ValueId, _r: u8) -> u8 {
        w_cap(self.rd, 64)
    }
}

impl<'a> Bits<'a> for aarch64::SubsShift {
    fn demand(&self, _v: ValueId, _r: u8) -> u8 {
        w_cap(self.rd, 64)
    }
}

impl<'a> Bits<'a> for aarch64::AddsImm {
    fn demand(&self, _v: ValueId, _r: u8) -> u8 {
        w_cap(self.rd, 64)
    }
}

impl<'a> Bits<'a> for aarch64::AddsShift {
    fn demand(&self, _v: ValueId, _r: u8) -> u8 {
        w_cap(self.rd, 64)
    }
}

/// 存数只读数据的低位；地址要全部位
impl<'a> Bits<'a> for aarch64::Strb {
    fn demand(&self, v: ValueId, _r: u8) -> u8 {
        if self.rn == v { 64 } else { 8 }
    }
}

impl<'a> Bits<'a> for aarch64::Strh {
    fn demand(&self, v: ValueId, _r: u8) -> u8 {
        if self.rn == v { 64 } else { 16 }
    }
}

impl<'a> Bits<'a> for aarch64::Str {
    fn demand(&self, v: ValueId, _r: u8) -> u8 {
        if self.rn != v && self.kind == DataKind::W { 32 } else { 64 }
    }
}

impl<'a> Bits<'a> for aarch64::StrbReg {
    fn demand(&self, v: ValueId, _r: u8) -> u8 {
        if self.rn == v || self.rm == v { 64 } else { 8 }
    }
}

impl<'a> Bits<'a> for aarch64::StrhReg {
    fn demand(&self, v: ValueId, _r: u8) -> u8 {
        if self.rn == v || self.rm == v { 64 } else { 16 }
    }
}

impl<'a> Bits<'a> for aarch64::StrReg {
    fn demand(&self, v: ValueId, _r: u8) -> u8 {
        if self.rn == v || self.rm == v || self.kind != aarch64::DataKind::W { 64 } else { 32 }
    }
}
