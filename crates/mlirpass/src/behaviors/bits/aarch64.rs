//! aarch64 机器方言的 [`Bits`]：取数的零 / 符号扩展、常量物化、位域、立即数 `and`、条件选择；
//! 存数只读数据的低位、扩展只读源的低位、低位只依赖低位的运算（加减乘、逻辑运算），以及 `w` 形式的运算只读操作数的低 32 位。

use mlirformat::dialects::aarch64::{self, DataKind, DataReg, Gpr};
use mlircontext::StaticSingleAssignment;
use mlircontext::ValueId;

use super::{on, Behaviors, Bits, Ext, Known, KnownMap};

pub(super) fn register(b: &mut Behaviors) {
    b.op::<aarch64::Ubfm>().bits();
    b.op::<aarch64::Sbfm>().bits();
    b.op::<aarch64::Movz>().bits();
    b.op::<aarch64::Movn>().bits();
    b.op::<aarch64::Movk>().bits();
    b.op::<aarch64::AndImm>().bits();
    b.op::<aarch64::Csel>().bits();
    b.op::<aarch64::Csinc>().bits();
    on(b, |_: &aarch64::Ldrb, _| Known::zext(8), |_, _, _| 64);
    on(b, |_: &aarch64::LdrbReg, _| Known::zext(8), |_, _, _| 64);
    on(b, |_: &aarch64::LdarB, _| Known::zext(8), |_, _, _| 64);
    on(b, |_: &aarch64::Ldrh, _| Known::zext(16), |_, _, _| 64);
    on(b, |_: &aarch64::LdrhReg, _| Known::zext(16), |_, _, _| 64);
    on(b, |_: &aarch64::LdarH, _| Known::zext(16), |_, _, _| 64);
    on(b, |_: &aarch64::Ldrsw, _| Known::sext(32), |_, _, _| 64);
    on(b, |_: &aarch64::LdrswReg, _| Known::sext(32), |_, _, _| 64);
    on(b, |o: &aarch64::Ldrsb, _| wide_sext(&o.rt, 8), |_, _, _| 64);
    on(b, |o: &aarch64::LdrsbReg, _| wide_sext(&o.rt, 8), |_, _, _| 64);
    on(b, |o: &aarch64::Ldrsh, _| wide_sext(&o.rt, 16), |_, _, _| 64);
    on(b, |o: &aarch64::LdrshReg, _| wide_sext(&o.rt, 16), |_, _, _| 64);
    // 逻辑运算与加减：低位只依赖低位
    on(b, |o: &aarch64::AndShift, k| unshifted(o.amount, k.get(o.rn).zero.min(k.get(o.rm).zero)), |o, v, r| w_cap(o.rd, shifted(o.rn, o.rm, o.shift, o.amount, v, r)));
    on(b, |o: &aarch64::OrrShift, k| unshifted(o.amount, k.get(o.rn).zero.max(k.get(o.rm).zero)), |o, v, r| w_cap(o.rd, shifted(o.rn, o.rm, o.shift, o.amount, v, r)));
    on(b, |o: &aarch64::EorShift, k| unshifted(o.amount, k.get(o.rn).zero.max(k.get(o.rm).zero)), |o, v, r| w_cap(o.rd, shifted(o.rn, o.rm, o.shift, o.amount, v, r)));
    // 进位最多多一位
    on(b, |o: &aarch64::AddShift, k| unshifted(o.amount, (k.get(o.rn).zero.max(k.get(o.rm).zero) + 1).min(64)), |o, v, r| w_cap(o.rd, shifted(o.rn, o.rm, o.shift, o.amount, v, r)));
    on(b, |_: &aarch64::SubShift, _| Known::UNKNOWN, |o, v, r| w_cap(o.rd, shifted(o.rn, o.rm, o.shift, o.amount, v, r)));
    on(b, |_: &aarch64::AddImm, _| Known::UNKNOWN, |o, _, r| w_cap(o.rd, r));
    on(b, |_: &aarch64::SubImm, _| Known::UNKNOWN, |o, _, r| w_cap(o.rd, r));
    on(b, |_: &aarch64::Madd, _| Known::UNKNOWN, |o, _, r| w_cap(o.rd, r));
    on(b, |_: &aarch64::Msub, _| Known::UNKNOWN, |o, _, r| w_cap(o.rd, r));
    // 要全部位（`w` 形式只读低 32 位），比较（`cmp w`）也一样
    on(b, |o: &aarch64::Lsrv, k| Known::zext(k.get(o.rn).zero), |o, _, _| w_cap(o.rd, 64));
    on(b, |o: &aarch64::Udiv, k| Known::zext(k.get(o.rn).zero), |o, _, _| w_cap(o.rd, 64));
    on(b, |_: &aarch64::Lslv, _| Known::UNKNOWN, |o, _, _| w_cap(o.rd, 64));
    on(b, |_: &aarch64::Asrv, _| Known::UNKNOWN, |o, _, _| w_cap(o.rd, 64));
    on(b, |_: &aarch64::Sdiv, _| Known::UNKNOWN, |o, _, _| w_cap(o.rd, 64));
    on(b, |_: &aarch64::SubsImm, _| Known::UNKNOWN, |o, _, _| w_cap(o.rd, 64));
    on(b, |_: &aarch64::SubsShift, _| Known::UNKNOWN, |o, _, _| w_cap(o.rd, 64));
    on(b, |_: &aarch64::AddsImm, _| Known::UNKNOWN, |o, _, _| w_cap(o.rd, 64));
    on(b, |_: &aarch64::AddsShift, _| Known::UNKNOWN, |o, _, _| w_cap(o.rd, 64));
    // 存数只读数据的低位；地址要全部位
    on(b, |_: &aarch64::Strb, _| Known::UNKNOWN, |o, v, _| if o.rn == v { 64 } else { 8 });
    on(b, |_: &aarch64::Strh, _| Known::UNKNOWN, |o, v, _| if o.rn == v { 64 } else { 16 });
    on(b, |_: &aarch64::Str, _| Known::UNKNOWN, |o, v, _| if o.rn != v && o.kind == DataKind::W { 32 } else { 64 });
    on(b, |_: &aarch64::StrbReg, _| Known::UNKNOWN, |o, v, _| if o.rn == v || o.rm == v { 64 } else { 8 });
    on(b, |_: &aarch64::StrhReg, _| Known::UNKNOWN, |o, v, _| if o.rn == v || o.rm == v { 64 } else { 16 });
    on(b, |_: &aarch64::StrReg, _| Known::UNKNOWN, |o, v, _| if o.rn == v || o.rm == v || o.kind != DataKind::W { 64 } else { 32 });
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

/// 第二个操作数没移位时结果只有低 `bits` 位，移了就不知道
fn unshifted(amount: u8, bits: u8) -> Known {
    if amount == 0 { Known::zext(bits) } else { Known::UNKNOWN }
}

/// 符号扩展取数：取到 `x` 寄存器时是低 `w` 位的符号扩展
fn wide_sext(rt: &DataReg, w: u8) -> Known {
    match rt {
        DataReg::Gpr(g) if g.wide => Known::sext(w),
        _ => Known::UNKNOWN,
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

