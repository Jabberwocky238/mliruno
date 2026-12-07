//! VEX / EVEX 编码与解码，以及上游向量 op（双重身份）共用的汇编 / 机器码读写骨架 [`VForm`]。不是 op。
//!
//! 写法按 Intel SDM 的 Opcode 列：`VEX.256.0F.WIG 52 /r` 即 `VForm { map: M0F, pp: NP, w: None, opcode: 0x52, .. }`，
//! 长度（`.128/.256/.512`）由寄存器宽度定（见 [`Variant`]）。操作数位置按 Op/En：`RVM` 为
//! 写的寄存器在 ModRM.reg，第一个源在 VEX.vvvv，第二个源在 ModRM.r/m；`RMV`（AMX 的 `tdp*`）后两个对调。
//!
//! 目前只有寄存器形式（ModRM.mod = 11），不带掩码 `{k}`、不带 `{z}`、不带广播与舍入。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Type, ValueId};

use super::common::asm_int;
use super::enc::{Rm, write_modrm};
use super::vreg::{TileElem, Tmm, VecWidth, Vreg};
use crate::{AsmCursor, McCursor, McOut, ParseError, PrintError, Reg, SsaCfg};

/// opcode 表（VEX.mmmmm / EVEX.mmm）
pub(super) const M0F: u8 = 1;
pub(super) const M0F38: u8 = 2;
pub(super) const M0F3A: u8 = 3;

/// 隐含前缀（VEX.pp）：无 / 66 / F3 / F2
pub(super) const NP: u8 = 0;
pub(super) const P66: u8 = 1;
pub(super) const PF3: u8 = 2;
pub(super) const PF2: u8 = 3;

/// 操作数的寄存器类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    /// 给定宽度的向量寄存器
    V(VecWidth),
    /// AMX tile 寄存器；`Some(e)`：读汇编 / 机器码时给值标上元素类型 `e`（已带别的元素类型的值不接受）
    T(Option<TileElem>),
}

impl Class {
    /// 值类型是不是本类的物理寄存器，是则给编号
    fn num(self, t: &Type<'_>) -> Result<Option<u8>, ()> {
        match self {
            Self::V(w) => Vreg::of_width(t, w).map(|r| r.num).ok_or(()),
            Self::T(e) => match Tmm::from_type(t) {
                Ok(r) if e.is_none() || r.elem.is_none() || r.elem == e => Ok(r.num),
                _ => Err(()),
            },
        }
    }

    fn of_asm(self, s: &str) -> Option<u8> {
        match self {
            Self::V(w) => Vreg::from_asm(s).filter(|r| r.width == w).and_then(|r| r.num),
            Self::T(_) => Tmm::from_asm(s).and_then(|r| r.num),
        }
    }

    fn name(self, n: u8) -> String {
        match self {
            Self::V(w) => Vreg::new(w, n).asm_name().unwrap_or_default(),
            Self::T(_) => Tmm::new(n, None).asm_name().unwrap_or_default(),
        }
    }

    fn reg_type(self, n: u8) -> Type<'static> {
        match self {
            Self::V(w) => Vreg::new(w, n).to_type(),
            Self::T(e) => Tmm::new(n, e).to_type(),
        }
    }

    fn unit(self, n: u8) -> u32 {
        match self {
            Self::V(w) => Vreg::new(w, n).unit(),
            Self::T(_) => Tmm::new(n, None).unit(),
        }
    }

    /// 编号上限（VEX 只能编 0..16）
    const fn limit(self, evex: bool) -> u8 {
        match self {
            Self::T(_) => 8,
            Self::V(_) if evex => 32,
            Self::V(_) => 16,
        }
    }
}

/// 一种长度下各操作数的寄存器类：`l` 为 VEX.L / EVEX.L'L；`vvvv` / `rm` 为 `None` 时该字段不用（编成全 1 / 0）
#[derive(Debug, Clone, Copy)]
pub(super) struct Variant {
    pub(super) l: u8,
    pub(super) dst: Class,
    pub(super) vvvv: Option<Class>,
    pub(super) rm: Option<Class>,
}

/// 读写时的操作数：`acc` 为 [`VForm::tied`] 时被累加的旧值（与 `dst` 同一寄存器），`v` / `rm` 为两个源；
/// 不用的为缺省值。`dst` 为结果类型。
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct VOps {
    pub(super) acc: ValueId,
    pub(super) v: ValueId,
    pub(super) rm: ValueId,
    pub(super) dst: Type<'static>,
}

/// 一条 VEX / EVEX 指令的形式
#[derive(Debug, Clone, Copy)]
pub(super) struct VForm {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) evex: bool,
    pub(super) map: u8,
    pub(super) pp: u8,
    /// `Some(w)`：W0 / W1；`None`：WIG（编成 0）
    pub(super) w: Option<bool>,
    pub(super) opcode: u8,
    /// 固定的 imm8（`vdpps .., 255`）
    pub(super) imm: Option<u8>,
    /// 写的寄存器同时是被累加的源（`vpdpbssd`、`tdpbssd`）
    pub(super) tied: bool,
    /// Op/En 为 `RMV`（`tdpbssd`）：汇编里第二个操作数是 r/m、第三个是 vvvv；否则为 `RVM`
    pub(super) rmv: bool,
    pub(super) variants: &'static [Variant],
}

/// 物理编号
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Phys {
    l: u8,
    reg: u8,
    vvvv: u8,
    rm: u8,
}

/// 解出的 VEX / EVEX 前缀
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Prefix {
    evex: bool,
    map: u8,
    pp: u8,
    w: bool,
    l: u8,
    /// 已取反还原的高位：reg 的第 3 / 4 位，r/m 的第 3 / 4 位（EVEX 寄存器形式的第 4 位在 X），vvvv 全部 5 位
    reg_hi: u8,
    rm_hi: u8,
    vvvv: u8,
    len: usize,
}

fn prefix(b: &[u8]) -> Option<Prefix> {
    match *b.first()? {
        0xC5 => {
            let p = *b.get(1)?;
            Some(Prefix { evex: false, map: M0F, pp: p & 3, w: false, l: p >> 2 & 1, reg_hi: (!p >> 7 & 1) << 3, rm_hi: 0, vvvv: !p >> 3 & 15, len: 2 })
        }
        0xC4 => {
            let (p0, p1) = (*b.get(1)?, *b.get(2)?);
            // VEX.X 只用于变址寄存器：寄存器形式里须为 1（取反后为 0）
            if !p0 >> 6 & 1 != 0 {
                return None;
            }
            Some(Prefix { evex: false, map: p0 & 0x1F, pp: p1 & 3, w: p1 >> 7 != 0, l: p1 >> 2 & 1, reg_hi: (!p0 >> 7 & 1) << 3, rm_hi: (!p0 >> 5 & 1) << 3, vvvv: !p1 >> 3 & 15, len: 3 })
        }
        0x62 => {
            let (p0, p1, p2) = (*b.get(1)?, *b.get(2)?, *b.get(3)?);
            if p0 & 8 != 0 || p1 & 4 == 0 || p2 & 0x97 != 0 {
                return None;
            }
            let reg_hi = (!p0 >> 7 & 1) << 3 | (!p0 >> 4 & 1) << 4;
            let rm_hi = (!p0 >> 5 & 1) << 3 | (!p0 >> 6 & 1) << 4;
            let vvvv = (!p1 >> 3 & 15) | (!p2 >> 3 & 1) << 4;
            Some(Prefix { evex: true, map: p0 & 7, pp: p1 & 3, w: p1 >> 7 != 0, l: p2 >> 5 & 3, reg_hi, rm_hi, vvvv, len: 4 })
        }
        _ => None,
    }
}

impl VForm {
    /// 写出编码
    fn emit(&self, ph: Phys, out: &mut McOut) -> Result<(), PrintError> {
        let mut b = Vec::with_capacity(12);
        let w = self.w.unwrap_or(false);
        let (r, rr) = (ph.reg >> 3 & 1, ph.reg >> 4 & 1);
        let (bb, x) = (ph.rm >> 3 & 1, ph.rm >> 4 & 1);
        let vvvv = !ph.vvvv & 15;
        if self.evex {
            b.push(0x62);
            b.push((r ^ 1) << 7 | (x ^ 1) << 6 | (bb ^ 1) << 5 | (rr ^ 1) << 4 | self.map);
            b.push(u8::from(w) << 7 | vvvv << 3 | 4 | self.pp);
            b.push(ph.l << 5 | (!ph.vvvv >> 4 & 1) << 3);
        } else if self.map == M0F && !w && bb == 0 {
            b.push(0xC5);
            b.push((r ^ 1) << 7 | vvvv << 3 | ph.l << 2 | self.pp);
        } else {
            b.push(0xC4);
            b.push((r ^ 1) << 7 | 1 << 6 | (bb ^ 1) << 5 | self.map);
            b.push(u8::from(w) << 7 | vvvv << 3 | ph.l << 2 | self.pp);
        }
        b.push(self.opcode);
        write_modrm(&mut b, ph.reg, &Rm::Reg(ph.rm), self.op)?;
        if let Some(i) = self.imm {
            b.push(i);
        }
        out.bytes(&b);
        Ok(())
    }

    /// 解码：前缀、opcode、ModRM（须为寄存器形式）、imm 都对上时给物理编号与字节数
    fn decode(&self, b: &[u8]) -> Option<(Phys, usize)> {
        let p = prefix(b)?;
        if p.evex != self.evex || p.map != self.map || p.pp != self.pp || self.w.is_some_and(|w| w != p.w) {
            return None;
        }
        if *b.get(p.len)? != self.opcode {
            return None;
        }
        let m = *b.get(p.len + 1)?;
        if m >> 6 != 3 {
            return None;
        }
        let ph = Phys { l: p.l, reg: (m >> 3 & 7) | p.reg_hi, vvvv: p.vvvv, rm: (m & 7) | p.rm_hi };
        let mut n = p.len + 2;
        if let Some(i) = self.imm {
            if *b.get(n)? != i {
                return None;
            }
            n += 1;
        }
        Some((ph, n))
    }

    fn variant(&self, l: u8) -> Option<&Variant> {
        self.variants.iter().find(|v| v.l == l)
    }

    /// MATCH 模式：EVEX 一个；VEX 为三字节 C4 与（0F 表、非 W1 时）两字节 C5 两个。不约束长度与寄存器编号。
    pub(super) const fn patterns(&self) -> [(u64, u64); 2] {
        let op = self.opcode as u64;
        let (wm, wv) = match self.w {
            Some(w) => (0x80u64, (w as u64) << 7),
            None => (0, 0),
        };
        if self.evex {
            let m = 0xFF | 0x0F << 8 | (0x07 | wm) << 16 | 0x97 << 24 | 0xFF << 32 | 0xC0 << 40;
            let v = 0x62 | (self.map as u64) << 8 | (0x04 | self.pp as u64 | wv) << 16 | op << 32 | 0xC0 << 40;
            return [(m, v), (m, v)];
        }
        let m3 = 0xFF | 0x1F << 8 | (0x03 | wm) << 16 | 0xFF << 24 | 0xC0 << 32;
        let v3 = 0xC4 | (self.map as u64) << 8 | (self.pp as u64 | wv) << 16 | op << 24 | 0xC0 << 32;
        let c5 = self.map == M0F && !matches!(self.w, Some(true));
        if !c5 {
            return [(m3, v3), (m3, v3)];
        }
        let m2 = 0xFF | 0x03 << 8 | 0xFF << 16 | 0xC0 << 24;
        let v2 = 0xC5 | (self.pp as u64) << 8 | op << 16 | 0xC0 << 24;
        [(m3, v3), (m2, v2)]
    }

    // ---- 汇编 ----

    /// 读 `mnemonic dst, [vvvv,] [rm][, imm]`
    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<VOps, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let dst = p.word()?;
        let mut words: Vec<&str> = Vec::with_capacity(2);
        let first = self.variants[0];
        for _ in 0..usize::from(first.vvvv.is_some()) + usize::from(first.rm.is_some()) {
            p.expect(",")?;
            words.push(p.word()?);
        }
        if let Some(i) = self.imm {
            p.expect(",")?;
            let v = asm_int(p)?;
            if v != i64::from(i) {
                return p.err(format!("{}：立即数只能是 {i}", self.mnemonic));
            }
        }
        p.end_line()?;
        // 按寄存器类挑出长度
        let lim = |c: Class, n: u8| n < c.limit(self.evex);
        let found = self.variants.iter().find_map(|v| {
            let d = v.dst.of_asm(dst).filter(|n| lim(v.dst, *n))?;
            let mut it = words.iter();
            let mut take = |c: Option<Class>| -> Option<Option<u8>> {
                match c {
                    Some(c) => Some(Some(c.of_asm(it.next()?).filter(|n| lim(c, *n))?)),
                    None => Some(None),
                }
            };
            let (vv, rm) = if self.rmv {
                let rm = take(v.rm)?;
                (take(v.vvvv)?, rm)
            } else {
                let vv = take(v.vvvv)?;
                (vv, take(v.rm)?)
            };
            Some((*v, d, vv, rm))
        });
        let Some((v, d, vv, rm)) = found else { return p.err(format!("{}：操作数寄存器不对", self.mnemonic)) };
        let mut ops = VOps { dst: v.dst.reg_type(d), ..VOps::default() };
        if self.tied {
            ops.acc = p.read_reg(ssa, v.dst.unit(d), v.dst.reg_type(d));
        }
        if let (Some(c), Some(n)) = (v.vvvv, vv) {
            ops.v = p.read_reg(ssa, c.unit(n), c.reg_type(n));
        }
        if let (Some(c), Some(n)) = (v.rm, rm) {
            ops.rm = p.read_reg(ssa, c.unit(n), c.reg_type(n));
        }
        p.def_reg(Some(v.dst.unit(d)));
        Ok(ops)
    }

    /// 寄存器分配后的物理编号；operand 还是 `vector<..>`（IR 身份）或虚拟寄存器时报错
    fn phys(&self, ops: &VOps, ssa: &SsaCfg<'_>) -> Result<Phys, PrintError> {
        let unalloc = || PrintError::new(format!("{}: 寄存器尚未分配（操作数还是向量类型或虚拟寄存器）", self.op));
        let num = |c: Class, t: &Type<'_>| -> Result<u8, PrintError> {
            let n = c.num(t).map_err(|()| unalloc())?.ok_or_else(unalloc)?;
            if n >= c.limit(self.evex) {
                return Err(PrintError::new(format!("{}: {} 超出编码范围", self.op, c.name(n))));
            }
            Ok(n)
        };
        for v in self.variants {
            let Ok(d) = num(v.dst, &ops.dst) else { continue };
            if self.tied && num(v.dst, ssa.value_type(ops.acc))? != d {
                return Err(PrintError::new(format!("{}: 累加的源须与结果同一寄存器", self.op)));
            }
            let vvvv = match v.vvvv {
                Some(c) => num(c, ssa.value_type(ops.v))?,
                None => 0,
            };
            let rm = match v.rm {
                Some(c) => num(c, ssa.value_type(ops.rm))?,
                None => 0,
            };
            return Ok(Phys { l: v.l, reg: d, vvvv, rm });
        }
        Err(unalloc())
    }

    pub(super) fn asm_print(&self, ops: &VOps, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let ph = self.phys(ops, ssa)?;
        let v = self.variant(ph.l).expect("phys 只给已有的长度");
        let mut s = format!("{} {}", self.mnemonic, v.dst.name(ph.reg));
        let vv = v.vvvv.map(|c| c.name(ph.vvvv));
        let rm = v.rm.map(|c| c.name(ph.rm));
        let order = if self.rmv { [rm, vv] } else { [vv, rm] };
        for x in order.into_iter().flatten() {
            s.push_str(&format!(", {x}"));
        }
        if let Some(i) = self.imm {
            s.push_str(&format!(", {i}"));
        }
        Ok(s)
    }

    // ---- 机器码 ----

    pub(super) fn mc_print(&self, ops: &VOps, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let ph = self.phys(ops, ssa)?;
        self.emit(ph, out)
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<VOps, ParseError> {
        let b = p.peek_bytes();
        let Some((ph, n)) = self.decode(b) else { return p.err(format!("不是 {} 的编码", self.op)) };
        let Some(v) = self.variant(ph.l).copied() else { return p.err(format!("{}：长度不对", self.op)) };
        let fits = |c: Option<Class>, n: u8| c.is_none_or(|c| n < c.limit(self.evex));
        // 不用的字段须为 0（vvvv 编成全 1）
        if !fits(Some(v.dst), ph.reg) || !fits(v.vvvv, ph.vvvv) || !fits(v.rm, ph.rm) || (v.vvvv.is_none() && ph.vvvv != 0) || (v.rm.is_none() && ph.rm != 0) {
            return p.err(format!("{}：寄存器字段不对", self.op));
        }
        // 重新编码须逐字节一致（能用 C5 却写成 C4 一类的另一写法挡下）
        let mut again = McOut::new();
        if self.emit(ph, &mut again).is_err() || again.as_bytes() != &b[..n] {
            return p.err(format!("{}：编码不是本方言能逐字节读回的形式", self.op));
        }
        p.advance(n);
        let mut ops = VOps { dst: v.dst.reg_type(ph.reg), ..VOps::default() };
        if self.tied {
            ops.acc = p.read_reg(ssa, v.dst.unit(ph.reg), v.dst.reg_type(ph.reg));
        }
        if let Some(c) = v.vvvv {
            ops.v = p.read_reg(ssa, c.unit(ph.vvvv), c.reg_type(ph.vvvv));
        }
        if let Some(c) = v.rm {
            ops.rm = p.read_reg(ssa, c.unit(ph.rm), c.reg_type(ph.rm));
        }
        p.def_reg(Some(v.dst.unit(ph.reg)));
        Ok(ops)
    }
}
