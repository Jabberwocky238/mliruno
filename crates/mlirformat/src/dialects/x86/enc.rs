//! 编码与解码的零件：前缀（66 / REX）、opcode、ModRM / SIB / 位移、立即数。不是 op。
//!
//! 只做 64 位模式、64 位寻址（不出 67 前缀）。读机器码时多余的 REX（不改含义的）暂不接受：
//! 读回要逐字节一致，而它不在任何字段里。

use alloc::format;
use alloc::vec::Vec;

use super::fixups::{ABS32S, REL32};
use super::mem::Disp;
use super::reg::Size;
use crate::{McOut, PrintError, Target};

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
}

/// ModRM 的 r/m：寄存器或内存
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Rm {
    Reg(u8),
    Mem(MemPhys),
}

/// 立即数及其字节数
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Imm {
    None,
    /// 1 字节
    B(i64),
    /// 2 字节
    W(i64),
    /// 4 字节
    D(i64),
    /// 8 字节
    Q(i64),
}

impl Imm {
    /// 按操作宽度取完整立即数（64 位为 4 字节、符号扩展）
    pub(super) const fn full(size: Size, v: i64) -> Self {
        match size {
            Size::B => Self::B(v),
            Size::W => Self::W(v),
            Size::D | Size::Q => Self::D(v),
        }
    }

    /// 字节数
    pub(super) const fn len(self) -> usize {
        match self {
            Self::None => 0,
            Self::B(_) => 1,
            Self::W(_) => 2,
            Self::D(_) => 4,
            Self::Q(_) => 8,
        }
    }

    fn write(self, b: &mut Vec<u8>) {
        match self {
            Self::None => {}
            Self::B(v) => b.push(v as u8),
            Self::W(v) => b.extend_from_slice(&(v as u16).to_le_bytes()),
            Self::D(v) => b.extend_from_slice(&(v as u32).to_le_bytes()),
            Self::Q(v) => b.extend_from_slice(&v.to_le_bytes()),
        }
    }
}

/// 一条指令的编码
#[derive(Debug, Clone)]
pub(super) struct Enc<'e> {
    /// 66 前缀（16 位操作）
    pub(super) p66: bool,
    /// REX.W（64 位操作）
    pub(super) w: bool,
    /// 用到 spl / bpl / sil / dil：即使没有别的位也要 REX
    pub(super) rex: bool,
    pub(super) opcode: &'e [u8],
    /// opcode+r：寄存器编号的低 3 位加在最后一个 opcode 字节上（高位进 REX.B）
    pub(super) plus: Option<u8>,
    /// ModRM：reg 字段（寄存器编号或 /digit）与 r/m
    pub(super) modrm: Option<(u8, &'e Rm)>,
    pub(super) imm: Imm,
}

impl Default for Enc<'_> {
    fn default() -> Self {
        Self { p66: false, w: false, rex: false, opcode: &[], plus: None, modrm: None, imm: Imm::None }
    }
}

/// 按操作宽度设好 66 / REX.W
pub(super) fn sized(size: Size) -> Enc<'static> {
    Enc { p66: size == Size::W, w: size == Size::Q, ..Enc::default() }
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

impl Enc<'_> {
    pub(super) fn emit(&self, out: &mut McOut, op: &str) -> Result<(), PrintError> {
        let mut b = Vec::with_capacity(16);
        if self.p66 {
            b.push(0x66);
        }
        let reg = self.modrm.map_or(0, |(r, _)| r);
        let (x, bb) = match self.modrm {
            Some((_, Rm::Reg(r))) => (0, *r),
            Some((_, Rm::Mem(m))) => (m.index.unwrap_or(0), m.base.unwrap_or(0)),
            None => (0, self.plus.unwrap_or(0)),
        };
        let bits = u8::from(self.w) << 3 | (reg >> 3 & 1) << 2 | (x >> 3 & 1) << 1 | (bb >> 3 & 1);
        if bits != 0 || self.rex {
            b.push(0x40 | bits);
        }
        b.extend_from_slice(self.opcode);
        if let Some(r) = self.plus {
            *b.last_mut().expect("opcode 不能为空") += r & 7;
        }
        let mut fixup = None;
        match self.modrm {
            None => {}
            Some((reg, Rm::Reg(r))) => b.push(0xC0 | (reg & 7) << 3 | (r & 7)),
            Some((reg, Rm::Mem(m))) => {
                let len = if m.disp_len != 0 { m.disp_len } else { canonical_disp_len(m.base, m.rip, &m.disp) };
                let v = match &m.disp {
                    Disp::Imm(v) => *v,
                    Disp::Symbol(_) => 0,
                };
                if (len == 1 && i8::try_from(v).is_err()) || i32::try_from(v).is_err() {
                    return Err(PrintError::new(format!("{op}: 位移 {v} 超出 {} 字节", len)));
                }
                if m.rip {
                    b.push((reg & 7) << 3 | 5);
                } else {
                    let need_sib = m.index.is_some() || m.base.is_none_or(|b| b & 7 == 4) || m.sib;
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
                if let Disp::Symbol(s) = &m.disp {
                    fixup = Some((b.len(), if m.rip { REL32 } else { ABS32S }, s));
                }
                match len {
                    0 => {}
                    1 => b.push(v as u8),
                    _ => b.extend_from_slice(&(v as u32).to_le_bytes()),
                }
            }
        }
        self.imm.write(&mut b);
        out.bytes(&b);
        if let Some((at, kind, s)) = fixup {
            out.fixup(at, kind, Target::Symbol(s.name.clone()), s.addend);
        }
        Ok(())
    }
}

/// 读到的前缀：66、REX，以及前缀的字节数
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Prefix {
    pub(super) p66: bool,
    pub(super) rex: u8,
    pub(super) len: usize,
}

impl Prefix {
    pub(super) const fn w(&self) -> bool {
        self.rex & 8 != 0
    }

    /// 操作宽度（`byte`：opcode 是 8 位形式）
    pub(super) const fn size(&self, byte: bool) -> Size {
        if byte {
            Size::B
        } else if self.w() {
            Size::Q
        } else if self.p66 {
            Size::W
        } else {
            Size::D
        }
    }
}

/// 读前缀：可选的 66，再可选的 REX（40..4F）
pub(super) fn prefix(b: &[u8]) -> Prefix {
    let mut p = Prefix::default();
    if b.first() == Some(&0x66) {
        p.p66 = true;
        p.len = 1;
    }
    if let Some(&r) = b.get(p.len)
        && r & 0xF0 == 0x40
    {
        p.rex = r;
        p.len += 1;
    }
    p
}

/// 读 ModRM（及 SIB、位移）：返回 reg 字段（含 REX.R）、r/m、字节数
pub(super) fn modrm(b: &[u8], rex: u8) -> Option<(u8, Rm, usize)> {
    let m = *b.first()?;
    let (md, reg, rm) = (m >> 6, (m >> 3 & 7) | (rex >> 2 & 1) << 3, m & 7);
    let (rx, rb) = ((rex >> 1 & 1) << 3, (rex & 1) << 3);
    if md == 3 {
        return Some((reg, Rm::Reg(rm | rb), 1));
    }
    let mut len = 1;
    let mut mp = MemPhys { base: None, index: None, scale: 1, disp: Disp::Imm(0), rip: false, disp_len: 0, sib: false };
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
        mp.index = (idx != 4).then_some(idx);
        if s & 7 == 5 && md == 0 {
            dlen = 4;
        } else {
            mp.base = Some((s & 7) | rb);
        }
        if mp.index.is_none() {
            // 没有变址时倍数无意义；不是 1 就是另一种写法，暂不接受
            if s >> 6 != 0 {
                return None;
            }
            mp.sib = mp.base.is_some_and(|b| b & 7 != 4);
        }
    } else if rm == 5 && md == 0 {
        mp.rip = true;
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
    if dlen != canonical_disp_len(mp.base, mp.rip, &mp.disp) {
        mp.disp_len = dlen;
    }
    Some((reg, Rm::Mem(mp), len))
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

/// MATCH 模式：开头的前缀之后是 `opcode`（至多 3 字节），再可选地约束 ModRM 的 mod（`Some(true)`：mod = 11）与 reg（/digit）。
///
/// 前缀组合：无、66、REX、66 + REX（REX 的各位不限）；`byte` 为 8 位形式的 opcode，只有无前缀与 REX 两种（重复一遍凑满）。
pub(super) const fn patterns(opcode: &[u8], byte: bool, reg_form: Option<bool>, digit: Option<u8>) -> [(u64, u64); 4] {
    // （前缀掩码，前缀值，前缀字节数）
    let pre: [(u64, u64, u32); 4] = if byte {
        [(0, 0, 0), (0xF0, 0x40, 1), (0, 0, 0), (0xF0, 0x40, 1)]
    } else {
        [(0, 0, 0), (0xFF, 0x66, 1), (0xF0, 0x40, 1), (0xF0FF, 0x4066, 2)]
    };
    let mut out = [(0u64, 0u64); 4];
    let mut i = 0;
    while i < 4 {
        let (mut m, mut v, n) = pre[i];
        let mut at = n * 8;
        let mut j = 0;
        while j < opcode.len() {
            m |= 0xFF << at;
            v |= (opcode[j] as u64) << at;
            at += 8;
            j += 1;
        }
        if let Some(rr) = reg_form
            && rr
        {
            m |= 0xC0 << at;
            v |= 0xC0 << at;
        }
        if let Some(d) = digit {
            m |= 0x38 << at;
            v |= ((d as u64) << 3) << at;
        }
        out[i] = (m, v);
        i += 1;
    }
    out
}
