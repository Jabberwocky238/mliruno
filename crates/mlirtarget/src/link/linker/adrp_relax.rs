//! AArch64 的 ADRP 松弛（同 lld 的 `AArch64Relaxer`，在套用重定位时做，不改布局，GOT 槽照留）：
//! - `adrp xn, :got:sym` + `ldr xn, [xn, :got_lo12:sym]` → `adrp xn, sym` + `add xn, xn, :lo12:sym`（符号在本模块定义、
//!   不是绝对符号 / TLS / ifunc，页差在 ±4GiB 内）；同一个符号在一个节里要么全松弛、要么全不松弛（中间可能有跳转目标）；
//! - `adrp xn, sym` + `add xn, xn, :lo12:sym`（含上一条改出来的）→ `nop` + `adr xn, sym`（离 `add` 处 ±1MiB 内）。
//!
//! 两条都要紧挨着、同一个符号、addend 为 0、寄存器相同。

use std::collections::HashSet;

use super::GotKey;
use crate::link::LinkArch;
use crate::link::arch::{RelocValue, get, put};

const R_AARCH64_ADR_PREL_LO21: u32 = 274;
const R_AARCH64_ADR_PREL_PG_HI21: u32 = 275;
const R_AARCH64_ADD_ABS_LO12_NC: u32 = 277;
const R_AARCH64_ADR_GOT_PAGE: u32 = 311;
const R_AARCH64_LD64_GOT_LO12_NC: u32 = 312;
const NOP: u32 = 0xd503_201f;

/// 一条重定位在松弛时要看的东西
pub(super) struct Item {
    pub(super) r_type: u32,
    /// 符号（同一个符号的键相同）
    pub(super) key: GotKey,
    /// 符号在本模块定义、可以不经 GOT
    pub(super) relaxable: bool,
    /// 重定位里写的 addend（`v.addend` 在指向合并节时已换算成 0，不能用来判断）
    pub(super) addend: i64,
    pub(super) v: RelocValue,
    /// 在输出节内容里的位置
    pub(super) at: usize,
}

fn page(v: i64) -> i64 {
    v & !0xFFF
}

fn word(data: &[u8], at: usize) -> Option<u32> {
    get(data, at, 4).ok().map(|w| w as u32)
}

/// 一个输入节的 ADRP 松弛
pub(super) struct AdrpRelax {
    /// 不能把 GOT 访问松弛掉的符号
    unsafe_got: HashSet<GotKey>,
}

impl AdrpRelax {
    /// 先扫一遍节里的 GOT 重定位，定哪些符号不能松弛
    pub(super) fn new(items: &[Item], data: &[u8]) -> Self {
        let mut unsafe_got = HashSet::new();
        let mut i = 0;
        while i < items.len() {
            let r = &items[i];
            if r.r_type == R_AARCH64_ADR_GOT_PAGE {
                if let Some(n) = items.get(i + 1)
                    && n.r_type == R_AARCH64_LD64_GOT_LO12_NC
                    && !unsafe_got.contains(&r.key)
                    && legal_adrp_ldr(r, n, data)
                {
                    i += 2;
                    continue;
                }
                unsafe_got.insert(r.key.clone());
            } else if r.r_type == R_AARCH64_LD64_GOT_LO12_NC {
                unsafe_got.insert(r.key.clone());
            }
            i += 1;
        }
        Self { unsafe_got }
    }

    /// 第 `i`、`i + 1` 条重定位松弛掉了（已改写指令并填值）就返回 `true`
    pub(super) fn try_pair(&self, arch: &impl LinkArch, items: &[Item], i: usize, data: &mut [u8]) -> Result<bool, String> {
        let (Some(a), Some(b)) = (items.get(i), items.get(i + 1)) else { return Ok(false) };
        match a.r_type {
            R_AARCH64_ADR_GOT_PAGE if b.r_type == R_AARCH64_LD64_GOT_LO12_NC && !self.unsafe_got.contains(&a.key) => {
                let reg = word(data, a.at).ok_or("ADRP 越过节末尾")? & 0x1f;
                put(data, a.at, 4, u64::from(0x9000_0000 | reg))?;
                put(data, b.at, 4, u64::from(0x9100_0000 | reg | reg << 5))?;
                let s = |v: &RelocValue| RelocValue { addend: 0, got_slot: 0, ..*v };
                let (va, vb) = (s(&a.v), s(&b.v));
                arch.apply(R_AARCH64_ADR_PREL_PG_HI21, &va, data, a.at)?;
                arch.apply(R_AARCH64_ADD_ABS_LO12_NC, &vb, data, b.at)?;
                adrp_add(arch, &va, &vb, data, a.at, b.at)?;
                Ok(true)
            }
            R_AARCH64_ADR_PREL_PG_HI21 if b.r_type == R_AARCH64_ADD_ABS_LO12_NC && a.key == b.key && a.addend == 0 && b.addend == 0 => {
                if !(a.at + 4 == b.at && adrp_add(arch, &a.v, &b.v, data, a.at, b.at)?) {
                    return Ok(false);
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}

/// lld 的 `isLegalAdrpLdrRelaxationCandidate`
fn legal_adrp_ldr(a: &Item, b: &Item, data: &[u8]) -> bool {
    if a.at + 4 != b.at || a.key != b.key || !a.relaxable || a.addend != 0 || b.addend != 0 {
        return false;
    }
    let (Some(adrp), Some(ldr)) = (word(data, a.at), word(data, b.at)) else { return false };
    if adrp & 0x9f00_0000 != 0x9000_0000 || ldr & 0x3b00_0000 != 0x3900_0000 || ldr >> 31 == 0 {
        return false;
    }
    let reg = adrp & 0x1f;
    if ldr & 0x1f != reg || (ldr >> 5) & 0x1f != reg {
        return false;
    }
    let val = page(a.v.symbol as i64).wrapping_sub(page(a.v.place as i64));
    (val << 31) >> 31 == val
}

/// lld 的 `tryRelaxAdrpAdd`：`adrp` + `add`（都已是指向符号的形式）→ `nop` + `adr`；指令不对或超出 ±1MiB 返回 `false`、不改
fn adrp_add(arch: &impl LinkArch, a: &RelocValue, b: &RelocValue, data: &mut [u8], at_a: usize, at_b: usize) -> Result<bool, String> {
    let (Some(adrp), Some(add)) = (word(data, at_a), word(data, at_b)) else { return Ok(false) };
    if adrp & 0x9f00_0000 != 0x9000_0000 || add & 0xffc0_0000 != 0x9100_0000 {
        return Ok(false);
    }
    let reg = adrp & 0x1f;
    if add & 0x1f != reg || (add >> 5) & 0x1f != reg {
        return Ok(false);
    }
    let val = (a.symbol as i64).wrapping_sub(b.place as i64);
    if !(-(1 << 20)..1 << 20).contains(&val) {
        return Ok(false);
    }
    put(data, at_a, 4, u64::from(NOP))?;
    put(data, at_b, 4, u64::from(0x1000_0000 | reg))?;
    arch.apply(R_AARCH64_ADR_PREL_LO21, &RelocValue { addend: 0, ..*b }, data, at_b)?;
    Ok(true)
}
