//! VEX / EVEX 编码与解码，以及上游向量 op（双重身份）共用的汇编 / 机器码读写骨架 [`VForm`]。不是 op。
//!
//! 两层：
//! - [`Raw`]：一条 VEX / EVEX 指令的全部字段（map、pp、W、L、opcode、ModRM.reg、vvvv、r/m、EVEX 的 aaa / z / b、imm8），
//!   写出与读回（[`Raw::emit`]、[`decode`]）。r/m 可以是内存（同传统编码的 ModRM / SIB / 位移，EVEX 的 disp8*N 压缩在这里做）。
//! - [`VForm`]：按 Intel SDM 的 Opcode 列写的一条指令（`VEX.256.0F.WIG 52 /r` 即
//!   `VForm { map: M0F, pp: NP, w: None, opcode: 0x52, .. }`），长度由寄存器宽度定（见 [`Variant`]）；
//!   操作数位置按 Op/En：`RVM` 为结果在 ModRM.reg、第一个源在 vvvv、第二个源在 r/m；`RMV`（AMX 的 `tdp*`）后两个对调。
//!   用于只有寄存器（或 r/m 为简单地址）的 op；掩码、舍入、立即数来自 operand 的 op 直接用 [`Raw`]。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, StaticSingleAssignment, Ty, ValueId};

use super::common::asm_int;
use super::enc::{MemPhys, Rm, modrm, write_modrm};
use super::mem::Disp;
use super::reg::{Gpr, Size};
use super::sdm::Mode;
use super::vreg::{Elem, Kreg, Tmm, VecWidth, Vreg};
use crate::{AsmCursor, FixupKind, McCursor, McOut, ParseError, PrintError, Printer, Reg, Target};

/// opcode 表（VEX.mmmmm / EVEX.mmm）
pub(super) const M0F: u8 = 1;
pub(super) const M0F38: u8 = 2;
pub(super) const M0F3A: u8 = 3;

/// 隐含前缀（VEX.pp）：无 / 66 / F3 / F2
pub(super) const NP: u8 = 0;
pub(super) const P66: u8 = 1;
pub(super) const PF3: u8 = 2;
pub(super) const PF2: u8 = 3;

// ---- 底层：编码字段 ----

/// 一条 VEX / EVEX 指令的编码字段
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Raw {
    pub(super) evex: bool,
    pub(super) map: u8,
    pub(super) pp: u8,
    pub(super) w: bool,
    /// VEX.L / EVEX.L'L（EVEX.b 为 1 的寄存器形式里是舍入方式）
    pub(super) l: u8,
    pub(super) opcode: u8,
    /// ModRM.reg（0..32）
    pub(super) reg: u8,
    /// vvvv（0..32；不用时为 0，编成全 1）
    pub(super) vvvv: u8,
    pub(super) rm: Rm,
    /// 有没有 ModRM（`vzeroupper` 没有：opcode 之后即结束）
    pub(super) modrm: bool,
    /// r/m 是通用寄存器（APX：EVEX 里第 4 位在 B4，向量寄存器在 X）
    pub(super) rm_gpr: bool,
    /// EVEX 掩码寄存器编号（0：不带掩码）
    pub(super) aaa: u8,
    /// EVEX `{z}`：清零而不是合并
    pub(super) z: bool,
    /// EVEX.b：寄存器形式里为 `{sae}` / 嵌入舍入，内存形式里为广播
    pub(super) b: bool,
    pub(super) imm: Option<u8>,
    /// EVEX 内存操作数 disp8*N 压缩的 N（1：不压缩）
    pub(super) n: u8,
    /// 机器模式（16、32 位只有 0..8 号寄存器）
    pub(super) mode: Mode,
    /// `{vex3}`：能用 2 字节 VEX（C5）也用 3 字节的（C4）
    pub(super) vex3: bool,
}

impl Default for Raw {
    fn default() -> Self {
        Self { evex: false, map: M0F, pp: NP, w: false, l: 0, opcode: 0, reg: 0, vvvv: 0, rm: Rm::Reg(0), modrm: true, rm_gpr: false, aaa: 0, z: false, b: false, imm: None, n: 1, mode: Mode::M64, vex3: false }
    }
}

impl Raw {
    /// 写出编码；`op` 用于报错
    pub(super) fn emit(&self, out: &mut McOut, op: &str) -> Result<(), PrintError> {
        let (b, fixup) = self.encode(op)?;
        out.bytes(&b);
        if let Some((at, kind, t, addend)) = fixup {
            out.fixup(at, kind, t, addend);
        }
        Ok(())
    }

    /// 编码的字节，以及符号位移要登记的 fixup（指令内位置，种类，目标，addend）
    pub(super) fn encode(&self, op: &str) -> Result<(Vec<u8>, Option<(usize, FixupKind, Target, i64)>), PrintError> {
        let mut b = Vec::with_capacity(16);
        if self.mode.no_rex() && (self.reg > 7 || self.vvvv > 7 || matches!(self.rm, Rm::Reg(m) if m > 7)) {
            return Err(PrintError::new(format!("{op}: 32 位模式只能用 0..8 号寄存器")));
        }
        let bits = self.mode.bits();
        if let Rm::Mem(m) = &self.rm
            && m.addr_prefix(bits)
        {
            b.push(0x67);
        }
        let (r, rr) = (self.reg >> 3 & 1, self.reg >> 4 & 1);
        // x / bb：X、B 位；x4 / b4：APX 的 X4、B4（EVEX 才有）
        let (x, bb, x4, b4) = match &self.rm {
            Rm::Reg(m) if self.rm_gpr => (0, m >> 3 & 1, 0, m >> 4 & 1),
            Rm::Reg(m) => (if self.evex { m >> 4 & 1 } else { 0 }, m >> 3 & 1, 0, 0),
            Rm::Mem(m) => {
                let idx = m.index.unwrap_or(0);
                (idx >> 3 & 1, m.base.unwrap_or(0) >> 3 & 1, if m.vsib == 0 { idx >> 4 & 1 } else { 0 }, m.base.unwrap_or(0) >> 4 & 1)
            }
        };
        if !self.evex && (self.reg > 15 || self.vvvv > 15 || matches!(self.rm, Rm::Reg(m) if m > 15) || x4 != 0 || b4 != 0) {
            return Err(PrintError::new(format!("{op}: VEX 只能编 0..16 号寄存器")));
        }
        let vvvv = !self.vvvv & 15;
        if self.evex {
            b.push(0x62);
            b.push((r ^ 1) << 7 | (x ^ 1) << 6 | (bb ^ 1) << 5 | (rr ^ 1) << 4 | b4 << 3 | self.map);
            b.push(u8::from(self.w) << 7 | vvvv << 3 | (x4 ^ 1) << 2 | self.pp);
            // V̄'：vvvv 的第 4 位；VSIB 时是变址的第 4 位
            let vhi = match &self.rm {
                Rm::Mem(m) if m.vsib != 0 => m.index.unwrap_or(0),
                _ => self.vvvv,
            };
            b.push(u8::from(self.z) << 7 | (self.l & 3) << 5 | u8::from(self.b) << 4 | (!vhi >> 4 & 1) << 3 | (self.aaa & 7));
        } else if self.map == M0F && !self.w && x == 0 && bb == 0 && !self.vex3 {
            b.push(0xC5);
            b.push((r ^ 1) << 7 | vvvv << 3 | (self.l & 1) << 2 | self.pp);
        } else {
            // 表 08 / 09 / 0A 是 XOP：转义字节 8F
            b.push(if self.map >= 8 { 0x8F } else { 0xC4 });
            b.push((r ^ 1) << 7 | (x ^ 1) << 6 | (bb ^ 1) << 5 | self.map);
            b.push(u8::from(self.w) << 7 | vvvv << 3 | (self.l & 1) << 2 | self.pp);
        }
        b.push(self.opcode);
        let rm = self.compressed();
        let fixup = if self.modrm { write_modrm(&mut b, self.reg, &rm, bits, op)?.map(|(at, kind, s)| (at, kind, Target::Symbol(s.name.clone()), s.addend)) } else { None };
        if let Some(i) = self.imm {
            b.push(i);
        }
        Ok((b, fixup))
    }

    /// EVEX 内存操作数的位移按 disp8*N 改写：能整除且商放得进 1 字节时写成 1 字节的商，否则放得进 1 字节也要写 4 字节
    fn compressed(&self) -> Rm {
        let Rm::Mem(m) = &self.rm else { return self.rm.clone() };
        let (true, Disp::Imm(v)) = (self.evex, &m.disp) else { return self.rm.clone() };
        let (v, n) = (*v, i64::from(self.n.max(1)));
        let mut m = m.clone();
        // 没有基址（`[2*rbp - 512]`）或 rip 相对：位移只能是 4 字节，不压缩
        if v == 0 || m.disp_len != 0 || m.base.is_none() || m.rip {
            return Rm::Mem(m);
        }
        if v % n == 0 && i8::try_from(v / n).is_ok() {
            m.disp = Disp::Imm(v / n);
            m.disp_len = 1;
        } else {
            m.disp_len = 4;
        }
        Rm::Mem(m)
    }
}

/// 读一条 VEX / EVEX 指令的编码字段与字节数；`imm` 为是否带 imm8，`n` 为 EVEX disp8*N 的 N，
/// `vsib` 为 r/m 是不是 VSIB 内存（见 [`MemPhys::vsib`]；EVEX 的 V̄' 是变址的第 4 位）。
/// 寄存器形式里 r/m 的高位（VEX 的 B，EVEX 的 B 与 X）已并入编号。`abits`：读 ModRM 的地址宽度（64 / 32 / 16）。
/// `has_modrm`：opcode 之后有没有 ModRM。
pub(super) fn decode(b: &[u8], imm: bool, n: u8, abits: u8, vsib: u8, has_modrm: bool) -> Option<(Raw, usize)> {
    let mut r = Raw { n, mode: if abits == 64 { Mode::M64 } else { Mode::M32 }, ..Raw::default() };
    // APX 的 B4、X4（EVEX 才有）
    let (mut b4, mut x4) = (0, 0);
    // 前缀之后的位置；R̄X̄B̄、R̄'、V̄' 已取反还原
    let (len, rx, xx, bx, rr, vhi) = match *b.first()? {
        0xC5 => {
            let p = *b.get(1)?;
            r.map = M0F;
            r.pp = p & 3;
            r.l = p >> 2 & 1;
            r.vvvv = !p >> 3 & 15;
            (2, !p >> 7 & 1, 0, 0, 0, 0)
        }
        // 8F 之后表号不小于 8 才是 XOP（否则是 POP r/m）
        0xC4 | 0x8F => {
            let (p0, p1) = (*b.get(1)?, *b.get(2)?);
            r.map = p0 & 0x1F;
            if (b[0] == 0x8F) != (r.map >= 8) {
                return None;
            }
            r.pp = p1 & 3;
            r.w = p1 >> 7 != 0;
            r.l = p1 >> 2 & 1;
            r.vvvv = !p1 >> 3 & 15;
            // 能写成 C5 却写了 C4
            r.vex3 = b[0] == 0xC4 && r.map == M0F && !r.w && p0 & 0x60 == 0x60;
            (3, !p0 >> 7 & 1, !p0 >> 6 & 1, !p0 >> 5 & 1, 0, 0)
        }
        0x62 => {
            let (p0, p1, p2) = (*b.get(1)?, *b.get(2)?, *b.get(3)?);
            r.evex = true;
            (b4, x4) = (p0 >> 3 & 1, !p1 >> 2 & 1);
            r.map = p0 & 7;
            r.pp = p1 & 3;
            r.w = p1 >> 7 != 0;
            r.vvvv = !p1 >> 3 & 15;
            r.z = p2 >> 7 != 0;
            r.l = p2 >> 5 & 3;
            r.b = p2 >> 4 & 1 != 0;
            r.aaa = p2 & 7;
            (4, !p0 >> 7 & 1, !p0 >> 6 & 1, !p0 >> 5 & 1, !p0 >> 4 & 1, !p2 >> 3 & 1)
        }
        _ => return None,
    };
    if vsib == 0 {
        r.vvvv |= vhi << 4;
    }
    r.opcode = *b.get(len)?;
    if !has_modrm {
        r.modrm = false;
        let at = len + 1;
        if imm {
            r.imm = Some(*b.get(at)?);
            return Some((r, at + 1));
        }
        return Some((r, at));
    }
    let rex = rx << 2 | xx << 1 | bx;
    let (reg, rm, mlen) = modrm(b.get(len + 1..)?, rex, abits, vsib)?;
    r.reg = reg | rr << 4;
    r.rm = match rm {
        // EVEX 寄存器形式：X 是 r/m 的第 4 位
        // EVEX 寄存器形式：r/m 的第 4 位，向量寄存器在 X，通用寄存器在 B4（两者不会同时为 1）
        Rm::Reg(m) => {
            r.rm_gpr = b4 != 0;
            Rm::Reg(m | if r.evex { (xx | b4) << 4 } else { 0 })
        }
        Rm::Mem(mut m) => {
            if vsib != 0 {
                m.index = m.index.map(|i| i | vhi << 4);
            } else {
                m.index = m.index.map(|i| i | x4 << 4);
            }
            m.base = m.base.map(|i| i | b4 << 4);
            // EVEX 的 1 字节位移是 disp8*N
            if r.evex && b[len + 1] >> 6 == 1
                && let Disp::Imm(v) = m.disp
            {
                m.disp = Disp::Imm(v * i64::from(n.max(1)));
                m.disp_len = 0;
            } else if r.evex {
                m.disp_len = if m.disp_len == 0 && matches!(m.disp, Disp::Imm(v) if v != 0) { 4 } else { m.disp_len };
            }
            Rm::Mem(m)
        }
    };
    let mut at = len + 1 + mlen;
    if imm {
        r.imm = Some(*b.get(at)?);
        at += 1;
    }
    Some((r, at))
}

/// 内存操作数 `[base]`（`index` 为 `Some`：`[base + index]`，SIB、倍数 1）
pub(super) fn mem(base: u8, index: Option<u8>) -> Rm {
    Rm::Mem(MemPhys { base: Some(base), index, scale: 1, disp: Disp::Imm(0), rip: false, disp_len: 0, sib: false, a32: false, seg: None, vsib: 0, a16: false })
}

/// 读到的内存操作数是不是 `[base]` / `[base + index]`（无位移、倍数 1），是则给 (base, index)
pub(super) fn plain_mem(rm: &Rm) -> Option<(u8, Option<u8>)> {
    match rm {
        Rm::Mem(m) if !m.rip && m.scale == 1 && m.disp == Disp::Imm(0) && m.disp_len == 0 && !m.sib => Some((m.base?, m.index)),
        _ => None,
    }
}

// ---- 汇编里的地址 ----

/// 读 `[base]` / `[base + index]` / `[base + index*1]` / `[base + 1*index]`（64 位通用寄存器）
pub(super) fn asm_addr(p: &mut AsmCursor<'_>) -> Result<(Gpr, Option<Gpr>), ParseError> {
    p.expect("[")?;
    let gpr = |p: &mut AsmCursor<'_>| -> Result<Gpr, ParseError> {
        let w = p.word()?;
        match Gpr::from_asm(w) {
            Some(g) if g.size == Size::Q => Ok(g),
            _ => p.err(format!("应为 64 位地址寄存器，读到 `{w}`")),
        }
    };
    let base = gpr(p)?;
    let mut index = None;
    if p.eat("+") {
        if p.eat("1") {
            p.expect("*")?;
            index = Some(gpr(p)?);
        } else {
            index = Some(gpr(p)?);
            if p.eat("*") {
                p.expect("1")?;
            }
        }
    }
    p.expect("]")?;
    Ok((base, index))
}

/// 写 `[base]` / `[base + index]`
pub(super) fn addr_text(base: u8, index: Option<u8>) -> String {
    let n = |r: u8| Gpr::q(r).asm_name().unwrap_or_default();
    match index {
        Some(i) => format!("[{} + {}]", n(base), n(i)),
        None => format!("[{}]", n(base)),
    }
}

/// 值 `v` 的 64 位通用寄存器的物理编号
pub(super) fn gpr_num(ssa: &StaticSingleAssignment<'_>, v: ValueId, op: &str) -> Result<u8, PrintError> {
    match Gpr::from_type(ssa.cfg().interners(), ssa.value(v).ty()) {
        Ok(Gpr { size: Size::Q, num: Some(n) }) => Ok(n),
        _ => Err(PrintError::new(format!("{op}: 地址 {} 不是已分配的 64 位通用寄存器", Printer::type_text(ssa.cfg().interners(), ssa.value(v).ty())))),
    }
}

/// 64 位通用寄存器 `n` 作地址读入的值（`elem`：被指向元素的类型，写进寄存器类型）
pub(super) fn read_addr(ssa: &mut StaticSingleAssignment<'_>, read: &mut impl FnMut(&mut StaticSingleAssignment<'_>, u32, Ty) -> ValueId, n: u8, elem: Option<Elem>) -> ValueId {
    let g = Gpr::q(n);
    let ty = match elem {
        Some(e) => super::vreg::reg_type(ssa.cfg().interners(), "x86.r64", Some(n), Some(e)),
        None => g.ty(ssa.cfg().interners()),
    };
    read(ssa, g.unit(), ty)
}

// ---- 操作数类 ----

/// 一个操作数位置上的东西
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    /// 给定宽度的向量寄存器；`Some(e)`：读汇编 / 机器码时给值标上元素类型 `e`（已带别的元素类型的值不接受）
    V(VecWidth, Option<Elem>),
    /// AMX tile 寄存器（元素类型同上）
    T(Option<Elem>),
    /// 内存 `<ptr> [base]`（只在 r/m）：`ptr` 为汇编里的宽度关键字（`word ptr`）；地址寄存器带被指向元素类型 `elem`
    Mem(&'static str, Option<Elem>),
    /// 内存 `[base + index]`（只在 r/m，AMX 的 sibmem）
    Sib,
}

impl Class {
    fn is_mem(self) -> bool {
        matches!(self, Self::Mem(..) | Self::Sib)
    }

    /// 值类型是不是本类的物理寄存器，是则给编号
    fn num(self, itn: &Interners, t: Ty) -> Result<Option<u8>, ()> {
        let ok = |want: Option<Elem>, have: Option<Elem>| want.is_none() || have.is_none() || want == have;
        match self {
            Self::V(w, e) => Vreg::of_width(itn, t, w).filter(|r| ok(e, r.elem)).map(|r| r.num).ok_or(()),
            Self::T(e) => Tmm::from_type(itn, t).ok().filter(|r| ok(e, r.elem)).map(|r| r.num).ok_or(()),
            Self::Mem(..) | Self::Sib => Err(()),
        }
    }

    fn of_asm(self, s: &str) -> Option<u8> {
        match self {
            Self::V(w, _) => Vreg::from_asm(s).filter(|r| r.width == w).and_then(|r| r.num),
            Self::T(_) => Tmm::from_asm(s).and_then(|r| r.num),
            Self::Mem(..) | Self::Sib => None,
        }
    }

    fn name(self, n: u8) -> String {
        match self {
            Self::V(w, _) => Vreg::new(w, n).asm_name(),
            Self::T(_) => Tmm::new(n, None).asm_name(),
            Self::Mem(..) | Self::Sib => None,
        }
        .unwrap_or_default()
    }

    fn reg_type(self, itn: &Interners, n: u8) -> Ty {
        match self {
            Self::V(w, e) => Vreg::new(w, n).of(e).ty(itn),
            Self::T(e) => Tmm::new(n, e).ty(itn),
            Self::Mem(..) | Self::Sib => Gpr::q(n).ty(itn),
        }
    }

    fn unit(self, n: u8) -> u32 {
        match self {
            Self::V(w, _) => Vreg::new(w, n).unit(),
            Self::T(_) => Tmm::new(n, None).unit(),
            Self::Mem(..) | Self::Sib => Gpr::q(n).unit(),
        }
    }

    /// 编号上限（VEX 只能编 0..16）
    const fn limit(self, evex: bool) -> u8 {
        match self {
            Self::T(_) => 8,
            Self::V(..) if evex => 32,
            _ => 16,
        }
    }
}

/// 一种长度下各操作数的类：`l` 为 VEX.L / EVEX.L'L；`vvvv` / `rm` 为 `None` 时该字段不用（编成全 1 / 0）
#[derive(Debug, Clone, Copy)]
pub(super) struct Variant {
    pub(super) l: u8,
    pub(super) dst: Class,
    pub(super) vvvv: Option<Class>,
    pub(super) rm: Option<Class>,
}

/// 读写时的操作数：`acc` 为 [`VForm::tied`] 时被累加的旧值（与 `dst` 同一寄存器），`v` / `rm` 为两个源
/// （r/m 是内存时 `rm` 为基址、`idx` 为变址）；不用的为缺省值。`dst` 为结果类型。
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct VOps {
    pub(super) acc: ValueId,
    pub(super) v: ValueId,
    pub(super) rm: ValueId,
    pub(super) idx: ValueId,
    pub(super) dst: Ty,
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

/// 物理编号（r/m 为内存时 `rm` 是基址、`idx` 是变址）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Phys {
    l: u8,
    reg: u8,
    vvvv: u8,
    rm: u8,
    idx: Option<u8>,
}

impl VForm {
    fn raw(&self, ph: Phys, v: &Variant) -> Raw {
        let rm = if v.rm.is_some_and(Class::is_mem) { mem(ph.rm, ph.idx) } else { Rm::Reg(ph.rm) };
        Raw {
            evex: self.evex,
            map: self.map,
            pp: self.pp,
            w: self.w.unwrap_or(false),
            l: ph.l,
            opcode: self.opcode,
            reg: ph.reg,
            vvvv: ph.vvvv,
            rm,
            imm: self.imm,
            ..Raw::default()
        }
    }

    fn variant(&self, l: u8) -> Option<&Variant> {
        self.variants.iter().find(|v| v.l == l)
    }

    /// r/m 是不是内存（各长度一致）
    fn rm_mem(&self) -> bool {
        self.variants[0].rm.is_some_and(Class::is_mem)
    }

    /// MATCH 模式：EVEX 一个；VEX 为三字节 C4 与（0F 表、非 W1 时）两字节 C5 两个。不约束长度与寄存器编号；
    /// r/m 为寄存器时约束 ModRM.mod = 11，为内存时约束 mod ≠ 11 做不到（留给解码）。
    pub(super) const fn patterns(&self) -> [(u64, u64); 2] {
        let op = self.opcode as u64;
        let (wm, wv) = match self.w {
            Some(w) => (0x80u64, (w as u64) << 7),
            None => (0, 0),
        };
        let reg_form = !matches!(self.variants[0].rm, Some(Class::Mem(..) | Class::Sib));
        let mm = if reg_form { 0xC0u64 } else { 0 };
        if self.evex {
            // P0 第 3 位是 APX 的 B4，不约束；P1 第 2 位：寄存器形式为 1；内存形式是 APX 的 X̄4（变址第 4 位），不约束
            let u = if reg_form { 0x07u64 } else { 0x03 };
            let m = 0xFF | 0x07 << 8 | (u | wm) << 16 | 0xFF << 32 | mm << 40;
            let v = 0x62 | (self.map as u64) << 8 | (0x04 | self.pp as u64 | wv) << 16 | op << 32 | mm << 40;
            return [(m, v), (m, v)];
        }
        let m3 = 0xFF | 0x1F << 8 | (0x03 | wm) << 16 | 0xFF << 24 | mm << 32;
        let v3 = 0xC4 | (self.map as u64) << 8 | (self.pp as u64 | wv) << 16 | op << 24 | mm << 32;
        let c5 = self.map == M0F && !matches!(self.w, Some(true));
        if !c5 {
            return [(m3, v3), (m3, v3)];
        }
        let m2 = 0xFF | 0x03 << 8 | 0xFF << 16 | mm << 24;
        let v2 = 0xC5 | (self.pp as u64) << 8 | op << 16 | mm << 24;
        [(m3, v3), (m2, v2)]
    }

    // ---- 汇编 ----

    /// 读 `mnemonic dst, [vvvv,] [rm][, imm]`（RMV 时 rm 在 vvvv 前；r/m 为内存时写 `<ptr> [base]` / `[base + index]`）
    pub(super) fn asm_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<VOps, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let dst = p.word()?;
        let first = self.variants[0];
        // 寄存器操作数先读成名字，内存操作数当场读成地址
        let mut words: Vec<&str> = Vec::with_capacity(2);
        let mut addr = None;
        // 内存操作数前的宽度关键字（`word`、`xmmword` …，后跟 `ptr`），按长度核对
        let mut ptr: Option<&str> = None;
        let order = if self.rmv { [first.rm, first.vvvv] } else { [first.vvvv, first.rm] };
        for c in order.into_iter().flatten() {
            p.expect(",")?;
            match c {
                Class::Mem(..) | Class::Sib => {
                    p.ws();
                    if !p.eat("[") {
                        ptr = Some(p.word()?);
                        if p.word()? != "ptr" {
                            return p.err(format!("{}：应写 `<宽度> ptr`", self.mnemonic));
                        }
                    } else {
                        p.reset(p.pos() - 1);
                    }
                    addr = Some(asm_addr(p)?);
                }
                _ => words.push(p.word()?),
            }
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
            let want = match v.rm {
                Some(Class::Mem(w, _)) => w.strip_suffix(" ptr"),
                _ => None,
            };
            if want != ptr {
                return None;
            }
            let d = v.dst.of_asm(dst).filter(|n| lim(v.dst, *n))?;
            let mut it = words.iter();
            let mut take = |c: Option<Class>| -> Option<Option<u8>> {
                match c {
                    Some(c) if c.is_mem() => Some(None),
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
        let mut ops = VOps { dst: v.dst.reg_type(ssa.cfg().interners(), d), ..VOps::default() };
        if self.tied {
            let ty = v.dst.reg_type(ssa.cfg().interners(), d);
            ops.acc = p.read_reg(ssa, v.dst.unit(d), ty);
        }
        if let (Some(c), Some(n)) = (v.vvvv, vv) {
            let ty = c.reg_type(ssa.cfg().interners(), n);
            ops.v = p.read_reg(ssa, c.unit(n), ty);
        }
        match (v.rm, rm, addr) {
            (Some(c), Some(n), _) => {
                let ty = c.reg_type(ssa.cfg().interners(), n);
                ops.rm = p.read_reg(ssa, c.unit(n), ty);
            }
            (Some(c), None, Some((base, index))) => {
                let elem = if let Class::Mem(_, e) = c { e } else { None };
                let base = base.num.unwrap_or(0);
                ops.rm = read_addr(ssa, &mut |s, u, t| p.read_reg(s, u, t), base, elem);
                if let Some(i) = index {
                    ops.idx = read_addr(ssa, &mut |s, u, t| p.read_reg(s, u, t), i.num.unwrap_or(0), None);
                }
            }
            _ => {}
        }
        if matches!(v.rm, Some(Class::Sib)) != addr.is_some_and(|(_, i)| i.is_some()) && v.rm.is_some_and(Class::is_mem) {
            return p.err(format!("{}：地址写法不对", self.mnemonic));
        }
        p.def_reg(Some(v.dst.unit(d)));
        Ok(ops)
    }

    /// 寄存器分配后的物理编号；operand 还是 `vector<..>`（IR 身份）或虚拟寄存器时报错
    fn phys(&self, ops: &VOps, ssa: &StaticSingleAssignment<'_>) -> Result<(Phys, &Variant), PrintError> {
        let unalloc = || PrintError::new(format!("{}: 寄存器尚未分配（操作数还是向量类型或虚拟寄存器）", self.op));
        let itn = ssa.cfg().interners();
        let num = |c: Class, t: Ty| -> Result<u8, PrintError> {
            let n = c.num(itn, t).map_err(|()| unalloc())?.ok_or_else(unalloc)?;
            if n >= c.limit(self.evex) {
                return Err(PrintError::new(format!("{}: {} 超出编码范围", self.op, c.name(n))));
            }
            Ok(n)
        };
        for v in self.variants {
            let Ok(d) = num(v.dst, ops.dst) else { continue };
            if self.tied && num(v.dst, ssa.value(ops.acc).ty())? != d {
                return Err(PrintError::new(format!("{}: 累加的源须与结果同一寄存器", self.op)));
            }
            let vvvv = match v.vvvv {
                Some(c) => num(c, ssa.value(ops.v).ty())?,
                None => 0,
            };
            let (rm, idx) = match v.rm {
                Some(Class::Mem(..)) => (gpr_num(ssa, ops.rm, self.op)?, None),
                Some(Class::Sib) => (gpr_num(ssa, ops.rm, self.op)?, Some(gpr_num(ssa, ops.idx, self.op)?)),
                Some(c) => (num(c, ssa.value(ops.rm).ty())?, None),
                None => (0, None),
            };
            if idx == Some(4) {
                return Err(PrintError::new(format!("{}: rsp 不能作变址", self.op)));
            }
            return Ok((Phys { l: v.l, reg: d, vvvv, rm, idx }, v));
        }
        Err(unalloc())
    }

    pub(super) fn asm_print(&self, ops: &VOps, ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
        let (ph, v) = self.phys(ops, ssa)?;
        let mut s = format!("{} {}", self.mnemonic, v.dst.name(ph.reg));
        let vv = v.vvvv.map(|c| c.name(ph.vvvv));
        let rm = v.rm.map(|c| match c {
            Class::Mem(ptr, _) => format!("{ptr} {}", addr_text(ph.rm, None)),
            Class::Sib => addr_text(ph.rm, ph.idx),
            c => c.name(ph.rm),
        });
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

    pub(super) fn mc_print(&self, ops: &VOps, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let (ph, v) = self.phys(ops, ssa)?;
        self.raw(ph, v).emit(out, self.op)
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<VOps, ParseError> {
        let b = p.peek_bytes();
        let bad = |p: &McCursor<'_>| p.err(format!("不是 {} 的编码", self.op));
        let Some((r, n)) = decode(b, self.imm.is_some(), 1, 64, 0, true) else { return bad(p) };
        if r.evex != self.evex || r.map != self.map || r.pp != self.pp || self.w.is_some_and(|w| w != r.w) || r.opcode != self.opcode || r.imm != self.imm {
            return bad(p);
        }
        if r.aaa != 0 || r.z || r.b {
            return p.err(format!("{}：不支持掩码、广播与舍入", self.op));
        }
        let Some(v) = self.variant(r.l).copied() else { return p.err(format!("{}：长度不对", self.op)) };
        let (rm, idx) = match (&r.rm, self.rm_mem()) {
            (Rm::Reg(m), false) => (*m, None),
            (Rm::Mem(_), true) => match plain_mem(&r.rm) {
                Some((base, index)) if matches!(v.rm, Some(Class::Sib)) == index.is_some() => (base, index),
                _ => return p.err(format!("{}：地址写法不支持", self.op)),
            },
            _ => return bad(p),
        };
        let ph = Phys { l: r.l, reg: r.reg, vvvv: r.vvvv, rm, idx };
        let fits = |c: Option<Class>, n: u8| c.is_none_or(|c| c.is_mem() || n < c.limit(self.evex));
        // 不用的字段须为 0（vvvv 编成全 1）
        if !fits(Some(v.dst), ph.reg) || !fits(v.vvvv, ph.vvvv) || !fits(v.rm, ph.rm) || (v.vvvv.is_none() && ph.vvvv != 0) || (v.rm.is_none() && ph.rm != 0) {
            return p.err(format!("{}：寄存器字段不对", self.op));
        }
        // 重新编码须逐字节一致（能用 C5 却写成 C4 一类的另一写法挡下）
        let mut again = McOut::new();
        if self.raw(ph, &v).emit(&mut again, self.op).is_err() || again.as_bytes() != &b[..n] {
            return p.err(format!("{}：编码不是本方言能逐字节读回的形式", self.op));
        }
        p.advance(n);
        let mut ops = VOps { dst: v.dst.reg_type(ssa.cfg().interners(), ph.reg), ..VOps::default() };
        if self.tied {
            let ty = v.dst.reg_type(ssa.cfg().interners(), ph.reg);
            ops.acc = p.read_reg(ssa, v.dst.unit(ph.reg), ty);
        }
        if let Some(c) = v.vvvv {
            let ty = c.reg_type(ssa.cfg().interners(), ph.vvvv);
            ops.v = p.read_reg(ssa, c.unit(ph.vvvv), ty);
        }
        match v.rm {
            Some(Class::Mem(_, e)) => ops.rm = read_addr(ssa, &mut |s, u, t| p.read_reg(s, u, t), ph.rm, e),
            Some(Class::Sib) => {
                ops.rm = read_addr(ssa, &mut |s, u, t| p.read_reg(s, u, t), ph.rm, None);
                ops.idx = read_addr(ssa, &mut |s, u, t| p.read_reg(s, u, t), ph.idx.unwrap_or(0), None);
            }
            Some(c) => {
                let ty = c.reg_type(ssa.cfg().interners(), ph.rm);
                ops.rm = p.read_reg(ssa, c.unit(ph.rm), ty);
            }
            None => {}
        }
        p.def_reg(Some(v.dst.unit(ph.reg)));
        Ok(ops)
    }
}

// ---- 带掩码的 EVEX 指令（直接用 Raw 的 op）共用的零件 ----

/// 值 `v` 的物理向量寄存器；`op` 用于报错
pub(super) fn vreg_of(ssa: &StaticSingleAssignment<'_>, v: ValueId, op: &str) -> Result<(Vreg, u8), PrintError> {
    vreg_ty(ssa.cfg().interners(), ssa.value(v).ty(), op)
}

/// 类型 `t` 的物理向量寄存器
pub(super) fn vreg_ty(itn: &Interners, t: Ty, op: &str) -> Result<(Vreg, u8), PrintError> {
    match Vreg::from_type(itn, t) {
        Ok(r) if r.num.is_some() => Ok((r, r.num.unwrap_or(0))),
        _ => Err(PrintError::new(format!("{op}: 寄存器尚未分配（{} 不是已分配的向量寄存器）", Printer::type_text(itn, t)))),
    }
}

/// 值 `v` 的物理掩码寄存器编号
pub(super) fn kreg_of(ssa: &StaticSingleAssignment<'_>, v: ValueId, op: &str) -> Result<u8, PrintError> {
    match Kreg::from_type(ssa.cfg().interners(), ssa.value(v).ty()) {
        Ok(Kreg { num: Some(n) }) => Ok(n),
        _ => Err(PrintError::new(format!("{op}: 掩码 {} 不是已分配的掩码寄存器", Printer::type_text(ssa.cfg().interners(), ssa.value(v).ty())))),
    }
}

/// 读汇编里的向量寄存器（`width` 为 `Some` 时须是这个宽度）
pub(super) fn asm_vreg(p: &mut AsmCursor<'_>, width: Option<VecWidth>) -> Result<Vreg, ParseError> {
    let w = p.word()?;
    match Vreg::from_asm(w) {
        Some(r) if width.is_none_or(|x| x == r.width) => Ok(r),
        _ => p.err(format!("寄存器 `{w}` 不对")),
    }
}

/// 读结果后面的 `{kN}`、`{z}`：返回掩码编号（没写为 0）与是否清零
pub(super) fn asm_mask(p: &mut AsmCursor<'_>) -> Result<(u8, bool), ParseError> {
    let mut k = 0;
    let mut z = false;
    while p.eat("{") {
        let w = p.word()?;
        match (w, Kreg::from_asm(w)) {
            ("z", _) if !z => z = true,
            (_, Some(Kreg { num: Some(n) })) if k == 0 && n != 0 && !z => k = n,
            _ => return p.err(format!("`{{{w}}}` 不对")),
        }
        p.expect("}")?;
    }
    if z && k == 0 {
        return p.err("`{z}` 须带掩码");
    }
    Ok((k, z))
}

/// 写 ` {kN}`、` {z}`
pub(super) fn mask_text(k: u8, z: bool) -> String {
    match (k, z) {
        (0, _) => String::new(),
        (k, false) => format!(" {{k{k}}}"),
        (k, true) => format!(" {{k{k}}} {{z}}"),
    }
}

/// 读机器码时的公共核对：解得出、重新编码逐字节一致；给出字段与字节数
pub(super) fn decode_exact(p: &McCursor<'_>, imm: bool, op: &str) -> Result<(Raw, usize), ParseError> {
    let b = p.peek_bytes();
    let Some((r, n)) = decode(b, imm, 1, 64, 0, true) else { return p.err(format!("不是 {op} 的编码")) };
    let mut again = McOut::new();
    if r.emit(&mut again, op).is_err() || again.as_bytes() != &b[..n] {
        return p.err(format!("{op}：编码不是本方言能逐字节读回的形式"));
    }
    Ok((r, n))
}

/// EVEX 指令的 MATCH 模式：map、pp、W（`None` 不约束）、opcode；`reg_form` 约束 ModRM.mod = 11
pub(super) const fn evex_pattern(map: u8, pp: u8, w: Option<bool>, opcode: u8, reg_form: bool) -> (u64, u64) {
    let (wm, wv) = match w {
        Some(w) => (0x80u64, (w as u64) << 7),
        None => (0, 0),
    };
    let mm = if reg_form { 0xC0u64 } else { 0 };
    // P0 第 3 位是 APX 的 B4，不约束；P1 第 2 位：寄存器形式为 1；内存形式是 APX 的 X̄4（变址第 4 位），不约束
    let u = if reg_form { 0x07u64 } else { 0x03 };
    (0xFF | 0x07 << 8 | (u | wm) << 16 | 0xFF << 32 | mm << 40, 0x62 | (map as u64) << 8 | (0x04 | pp as u64 | wv) << 16 | (opcode as u64) << 32 | mm << 40)
}

/// 三字节 VEX（C4）指令的 MATCH 模式
pub(super) const fn vex3_pattern(map: u8, pp: u8, w: Option<bool>, opcode: u8, reg_form: bool) -> (u64, u64) {
    let (wm, wv) = match w {
        Some(w) => (0x80u64, (w as u64) << 7),
        None => (0, 0),
    };
    let mm = if reg_form { 0xC0u64 } else { 0 };
    (0xFF | 0x1F << 8 | (0x03 | wm) << 16 | 0xFF << 24 | mm << 32, 0xC4 | (map as u64) << 8 | (pp as u64 | wv) << 16 | (opcode as u64) << 24 | mm << 32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(r: &Raw) -> Vec<u8> {
        let mut out = McOut::new();
        r.emit(&mut out, "t").unwrap();
        out.into_parts().0
    }

    /// EVEX 内存操作数的 disp8*N（参考：llvm-mc `vdpbf16ps zmm0, zmm1, zmmword ptr [rax + 64]` 等）
    #[test]
    fn disp8n() {
        let at = |d: i64| Rm::Mem(MemPhys { base: Some(0), index: None, scale: 1, disp: Disp::Imm(d), rip: false, disp_len: 0, sib: false, a32: false, seg: None, vsib: 0, a16: false });
        let r = |d| Raw { evex: true, map: M0F38, pp: PF3, l: 2, opcode: 0x52, vvvv: 1, rm: at(d), n: 64, ..Raw::default() };
        // [rax + 64]：1 字节位移 1
        assert_eq!(bytes(&r(64)), [0x62, 0xF2, 0x76, 0x48, 0x52, 0x40, 0x01]);
        // [rax + 32]：64 不整除，4 字节位移
        assert_eq!(bytes(&r(32)), [0x62, 0xF2, 0x76, 0x48, 0x52, 0x80, 0x20, 0x00, 0x00, 0x00]);
        // 读回
        for d in [64, 32, -8192, 0] {
            let b = bytes(&r(d));
            let (back, n) = decode(&b, false, 64, 64, 0, true).unwrap();
            assert_eq!(n, b.len());
            assert_eq!(bytes(&back), b, "{d}");
        }
    }
}
