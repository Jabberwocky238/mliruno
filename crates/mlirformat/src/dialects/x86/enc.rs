//! 编码与解码的零件：ModRM / SIB / 位移、立即数（传统编码与 VEX / EVEX 共用；整条传统指令见 `sdm.rs`）。不是 op。
//!
//! 64 位模式里基址、变址为 32 位寄存器时出 `67` 前缀；32 位模式（`X86::i386`）缺省 32 位寻址，没有 rip 相对，
//! `[disp32]` 不带 SIB；16 位寻址（`[bx + si]`）在 32 位模式出 `67`，16 位模式（`X86::code16`）是缺省、32 位寻址出 `67`。

use alloc::format;
use alloc::vec::Vec;

use super::fixups::{ABS32S, REL32};
use super::mem::Disp;
use super::symbol::Symbol;
use crate::{FixupKind, PrintError};

/// 编码用的内存操作数（寄存器已换成物理编号）
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct MemPhys {
    pub(super) base: Option<u8>,
    pub(super) index: Option<u8>,
    pub(super) scale: u8,
    pub(super) disp: Disp,
    pub(super) rip: bool,
    pub(super) disp_len: u8,
    pub(super) sib: bool,
    /// 基址、变址是 32 位寄存器（没有基址、变址时为 `false`）
    pub(super) a32: bool,
    /// 段超越前缀（0..5 依次 `es` `cs` `ss` `ds` `fs` `gs`）
    pub(super) seg: Option<u8>,
    /// VSIB（gather / scatter）：变址是向量寄存器（0：通用寄存器；1 / 2 / 3：`xmm` / `ymm` / `zmm`，编号可到 31）
    pub(super) vsib: u8,
    /// 16 位寻址：基址、变址是 `bx` / `bp` / `si` / `di`（编号 3 / 5 / 6 / 7），位移至多 2 字节
    pub(super) a16: bool,
}

impl MemPhys {
    /// 段超越前缀的字节
    pub(super) fn seg_prefix(&self) -> Option<u8> {
        self.seg.and_then(|s| [0x26, 0x2E, 0x36, 0x3E, 0x64, 0x65].get(usize::from(s)).copied())
    }

    /// 汇编里的 `{disp8}` / `{disp32}`（`len` 1 / 4；0：没写）：位移照这个长度编（与规范长度相同时不记）。
    /// 编不了的（没有基址、rip 相对时的 1 字节，放不进 1 字节的位移）照旧
    pub(super) fn force_disp(&mut self, len: u8) {
        let canon = canonical_disp_len(self.base, self.rip, &self.disp);
        let ok = match (len, &self.disp) {
            (1, Disp::Imm(v)) => self.base.is_some() && !self.rip && i8::try_from(*v).is_ok(),
            (4, _) => self.base.is_some() || self.rip || self.index.is_some(),
            _ => false,
        };
        if ok && len != canon {
            self.disp_len = len;
        }
    }

    /// 要 `67` 前缀：寻址宽度不是模式的缺省（`bits`：64 / 32 / 16）
    pub(super) fn addr_prefix(&self, bits: u8) -> bool {
        match bits {
            16 => self.a32,
            32 => self.a16,
            _ => self.a32,
        }
    }
}

/// ModRM 的 r/m：寄存器或内存
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Rm {
    Reg(u8),
    Mem(MemPhys),
}

/// 位移的规范长度（0 / 1 / 4）：没有基址或 rip 相对为 4；rbp / r13 作基址至少 1
fn canonical_disp_len(base: Option<u8>, rip: bool, disp: &Disp) -> u8 {
    match (base, disp) {
        (None, _) | (_, Disp::Symbol(_)) => 4,
        _ if rip => 4,
        (Some(b), Disp::Imm(0)) if b & 7 != 5 => 0,
        (Some(_), Disp::Imm(v)) if i8::try_from(*v).is_ok() => 1,
        _ => 4,
    }
}

/// 16 位寻址的 r/m（mod 00..10 时）：基址、变址的组合（编号 bx 3、bp 5、si 6、di 7）
const RM16: [(Option<u8>, Option<u8>); 8] = [(Some(3), Some(6)), (Some(3), Some(7)), (Some(5), Some(6)), (Some(5), Some(7)), (Some(6), None), (Some(7), None), (Some(5), None), (Some(3), None)];

/// 写 16 位寻址的 ModRM 与位移
fn write_modrm16<'m>(b: &mut Vec<u8>, reg: u8, m: &'m MemPhys, op: &str) -> Result<Option<(usize, FixupKind, &'m Symbol)>, PrintError> {
    let v = match &m.disp {
        Disp::Imm(v) => *v,
        Disp::Symbol(_) => return Err(PrintError::new(format!("{op}: 16 位寻址不支持符号位移"))),
    };
    if !(-32768..=65535).contains(&v) {
        return Err(PrintError::new(format!("{op}: 位移 {v} 超出 16 位")));
    }
    // `[si + bx]` 与 `[bx + si]` 同；只有一个寄存器时放在基址
    let (x, y) = match (m.base, m.index) {
        (Some(p), Some(q)) if matches!(p, 6 | 7) => (Some(q), Some(p)),
        (None, Some(q)) => (Some(q), None),
        other => other,
    };
    if x.is_none() {
        // [disp16]：mod 00、r/m 110
        b.push((reg & 7) << 3 | 6);
        b.extend_from_slice(&(v as u16).to_le_bytes());
        return Ok(None);
    }
    let Some(rm) = RM16.iter().position(|c| *c == (x, y)) else {
        return Err(PrintError::new(format!("{op}: 16 位寻址只能是 bx / bp 加 si / di 的组合")));
    };
    let canon = if v == 0 && rm != 6 { 0 } else if i8::try_from(v).is_ok() { 1 } else { 2 };
    let len = match m.disp_len {
        0 => canon,
        4 => 2,
        n => n,
    };
    if (len == 1 && i8::try_from(v).is_err()) || (len == 0 && (v != 0 || rm == 6)) || m.index.is_some() && m.scale != 1 {
        return Err(PrintError::new(format!("{op}: 16 位寻址的位移 / 倍数不对")));
    }
    b.push(len.min(2) << 6 | (reg & 7) << 3 | rm as u8);
    match len {
        0 => {}
        1 => b.push(v as u8),
        _ => b.extend_from_slice(&(v as u16).to_le_bytes()),
    }
    Ok(None)
}

/// 写 ModRM（及 SIB、位移）：`reg` 为 reg 字段（只取低 3 位）。返回位移里符号要登记的 fixup（字节位置、种类、符号）。
/// 传统编码与 VEX / EVEX 共用。
/// `bits`：模式（64 / 32 / 16）。
pub(super) fn write_modrm<'m>(b: &mut Vec<u8>, reg: u8, rm: &'m Rm, bits: u8, op: &str) -> Result<Option<(usize, FixupKind, &'m Symbol)>, PrintError> {
    let m = match rm {
        Rm::Reg(r) => {
            b.push(0xC0 | (reg & 7) << 3 | (r & 7));
            return Ok(None);
        }
        Rm::Mem(m) => m,
    };
    let m32 = bits != 64;
    // 定寻址宽度的寄存器（VSIB 的向量变址不算）
    let regs = m.base.is_some() || (m.index.is_some() && m.vsib == 0);
    if m.a16 || (bits == 16 && !regs && !m.a32 && !m.sib && m.vsib == 0) {
        if !m32 || m.rip || m.sib || m.vsib != 0 {
            return Err(PrintError::new(format!("{op}: 64 位模式没有 16 位寻址")));
        }
        return write_modrm16(b, reg, m, op);
    }
    let len = if m.disp_len != 0 { m.disp_len } else { canonical_disp_len(m.base, m.rip, &m.disp) };
    let v = match &m.disp {
        Disp::Imm(v) => *v,
        Disp::Symbol(_) => 0,
    };
    // 32 位寻址可写无符号位移（取低 32 位）
    if (len == 1 && i8::try_from(v).is_err()) || !(i64::from(i32::MIN)..=i64::from(u32::MAX)).contains(&v) {
        return Err(PrintError::new(format!("{op}: 位移 {v} 超出 {} 字节", len)));
    }
    if m32 && (m.rip || (regs && !m.a32) || m.base.is_some_and(|r| r > 7) || m.index.is_some_and(|r| r > 7)) {
        return Err(PrintError::new(format!("{op}: 32 位模式只能用 eax..edi 寻址，没有 rip 相对")));
    }
    if m32 && !regs && !m.sib && m.vsib == 0 {
        // 32 位模式的 [disp32]：mod 00、r/m 101，不带 SIB
        b.push((reg & 7) << 3 | 5);
    } else if m.rip {
        b.push((reg & 7) << 3 | 5);
    } else {
        let need_sib = m.index.is_some() || m.base.is_none_or(|b| b & 7 == 4) || m.sib || m.vsib != 0;
        let md = match (m.base, len) {
            (None, _) => 0,
            (_, 0) => 0,
            (_, 1) => 1,
            _ => 2,
        };
        if m.base.is_none() && len != 4 {
            return Err(PrintError::new(format!("{op}: 没有基址时位移须是 4 字节")));
        }
        if m.base.is_some_and(|b| b & 7 == 5) && len == 0 {
            return Err(PrintError::new(format!("{op}: rbp / r13 作基址时位移不能省")));
        }
        b.push(md << 6 | (reg & 7) << 3 | if need_sib { 4 } else { m.base.unwrap_or(0) & 7 });
        if need_sib {
            let ss = m.scale.trailing_zeros() as u8;
            b.push(ss << 6 | (m.index.unwrap_or(4) & 7) << 3 | m.base.map_or(5, |b| b & 7));
        }
    }
    let fixup = match &m.disp {
        Disp::Symbol(s) => Some((b.len(), if m.rip { REL32 } else { ABS32S }, s)),
        Disp::Imm(_) => None,
    };
    match len {
        0 => {}
        1 => b.push(v as u8),
        _ => b.extend_from_slice(&(v as u32).to_le_bytes()),
    }
    Ok(fixup)
}

/// 读 ModRM（及 SIB、位移）：返回 reg 字段（含 REX.R）、r/m、字节数。`bits`：寻址宽度（64；32：32 位模式的缺省；
/// 16：16 位寻址）。`vsib`：r/m 是 VSIB 内存（见 [`MemPhys::vsib`]），须带 SIB，变址字段 100 也是寄存器
pub(super) fn modrm(b: &[u8], rex: u8, bits: u8, vsib: u8) -> Option<(u8, Rm, usize)> {
    if bits == 16 && b.first().is_some_and(|m| m >> 6 != 3) {
        return modrm16(b);
    }
    let m32 = bits != 64;
    let m = *b.first()?;
    // rex：低 4 位 W R X B，第 4..6 位 B4 X4 R4（APX）
    let (md, reg, rm) = (m >> 6, (m >> 3 & 7) | (rex >> 2 & 1) << 3 | (rex >> 6 & 1) << 4, m & 7);
    let (rx, rb) = ((rex >> 1 & 1) << 3 | (rex >> 5 & 1) << 4, (rex & 1) << 3 | (rex >> 4 & 1) << 4);
    if md == 3 {
        return Some((reg, Rm::Reg(rm | rb), 1));
    }
    let mut len = 1;
    let mut mp = MemPhys { base: None, index: None, scale: 1, disp: Disp::Imm(0), rip: false, disp_len: 0, sib: false, a32: false, seg: None, vsib, a16: false };
    if vsib != 0 && rm != 4 {
        return None;
    }
    let mut dlen = match md {
        1 => 1,
        2 => 4,
        _ => 0,
    };
    if rm == 4 {
        let s = *b.get(1)?;
        len = 2;
        mp.scale = 1 << (s >> 6);
        let idx = (s >> 3 & 7) | rx;
        mp.index = (idx != 4 || vsib != 0).then_some(idx);
        if s & 7 == 5 && md == 0 {
            dlen = 4;
        } else {
            mp.base = Some((s & 7) | rb);
        }
        if mp.index.is_none() {
            // 没有变址时倍数无意义，写了就是另一种写法（`[rsi + 4*riz]`），照样记下；32 位模式的 [disp32] 本不用 SIB
            mp.sib = mp.base.is_some_and(|b| b & 7 != 4) || (m32 && mp.base.is_none()) || s >> 6 != 0;
        }
    } else if rm == 5 && md == 0 {
        mp.rip = !m32;
        dlen = 4;
    } else {
        mp.base = Some(rm | rb);
    }
    let v = match dlen {
        0 => 0,
        1 => i64::from(*b.get(len)? as i8),
        _ => i64::from(i32::from_le_bytes(b.get(len..len + 4)?.try_into().ok()?)),
    };
    len += dlen as usize;
    mp.disp = Disp::Imm(v);
    mp.a32 = m32 && (mp.base.is_some() || (mp.index.is_some() && vsib == 0));
    if dlen != canonical_disp_len(mp.base, mp.rip, &mp.disp) {
        mp.disp_len = dlen;
    }
    Some((reg, Rm::Mem(mp), len))
}

/// 读 16 位寻址的 ModRM 与位移（mod 不是 11）
fn modrm16(b: &[u8]) -> Option<(u8, Rm, usize)> {
    let m = *b.first()?;
    let (md, reg, rm) = (m >> 6, m >> 3 & 7, usize::from(m & 7));
    let mut mp = MemPhys { base: None, index: None, scale: 1, disp: Disp::Imm(0), rip: false, disp_len: 0, sib: false, a32: false, seg: None, vsib: 0, a16: true };
    let dlen = match (md, rm) {
        (0, 6) => 2,
        (0, _) => 0,
        (1, _) => 1,
        _ => 2,
    };
    if !(md == 0 && rm == 6) {
        (mp.base, mp.index) = RM16[rm];
    }
    let v = match dlen {
        0 => 0,
        1 => i64::from(*b.get(1)? as i8),
        _ => i64::from(i16::from_le_bytes([*b.get(1)?, *b.get(2)?])),
    };
    mp.disp = Disp::Imm(v);
    let canon = if mp.base.is_none() { 2 } else if v == 0 && !(md != 0 && rm == 6) { 0 } else if i8::try_from(v).is_ok() { 1 } else { 2 };
    if dlen != canon {
        mp.disp_len = dlen;
    }
    Some((reg, Rm::Mem(mp), 1 + dlen as usize))
}

/// 读 `n` 字节的小端立即数，按有符号扩展
pub(super) fn imm(b: &[u8], n: usize) -> Option<i64> {
    let s = b.get(..n)?;
    Some(match n {
        1 => i64::from(s[0] as i8),
        2 => i64::from(i16::from_le_bytes([s[0], s[1]])),
        4 => i64::from(i32::from_le_bytes([s[0], s[1], s[2], s[3]])),
        _ => i64::from_le_bytes(s.try_into().ok()?),
    })
}

