//! AArch64 的静态链接重定位（AAELF64）。只支持小端。

use super::arch::{check_align, check_either, check_signed, insn, put};
use super::{LinkArch, RelocValue};
use crate::{Aarch64, ElfArch};

fn page(v: i64) -> i64 {
    v & !0xFFF
}

/// `adr` / `adrp` 的 21 位立即数（immlo 在 29..30，immhi 在 5..23）
fn adr_imm(w: u32, imm: i64) -> u32 {
    let imm = imm as u32 & 0x1F_FFFF;
    (w & !(0x3 << 29 | 0x7_FFFF << 5)) | (imm & 0x3) << 29 | (imm >> 2) << 5
}

/// 位于 `lo..lo+n` 的立即数字段
fn field(w: u32, lo: u32, n: u32, v: i64) -> u32 {
    let mask = ((1u32 << n) - 1) << lo;
    (w & !mask) | ((v as u32) << lo & mask)
}

impl LinkArch for Aarch64 {
    fn page_size(&self) -> u64 {
        0x1_0000
    }

    fn uses_got(&self, r_type: u32) -> bool {
        matches!(r_type, 311 | 312)
    }

    fn apply(&self, r_type: u32, v: &RelocValue, data: &mut [u8], at: usize) -> Result<(), String> {
        if ElfArch::big_endian(self) {
            return Err("aarch64_be 的链接还不支持".into());
        }
        let name = |n: &str| format!("R_AARCH64_{n}");
        // 对未定义弱符号的跳转：跳到下一条指令（同 lld）
        let branch = |v: &RelocValue| if v.undefined_weak { 4 } else { v.pc() };
        match r_type {
            0 => {}
            257 => put(data, at, 8, v.sa() as u64)?,
            258 => {
                check_either(v.sa(), 32, &name("ABS32"))?;
                put(data, at, 4, v.sa() as u64)?;
            }
            259 => {
                check_either(v.sa(), 16, &name("ABS16"))?;
                put(data, at, 2, v.sa() as u64)?;
            }
            260 => put(data, at, 8, v.pc() as u64)?,
            261 => {
                check_signed(v.pc(), 32, &name("PREL32"))?;
                put(data, at, 4, v.pc() as u64)?;
            }
            262 => {
                check_signed(v.pc(), 16, &name("PREL16"))?;
                put(data, at, 2, v.pc() as u64)?;
            }
            // MOVW_UABS_G0..G3（含 _NC）
            263..=269 => {
                let k = (r_type - 263) / 2;
                let x = (v.sa() as u64 >> (16 * k)) as i64 & 0xFFFF;
                insn(data, at, |w| field(w, 5, 16, x))?;
            }
            273 => {
                let x = v.pc();
                check_signed(x, 21, &name("LD_PREL_LO19"))?;
                check_align(x, 4, &name("LD_PREL_LO19"))?;
                insn(data, at, |w| field(w, 5, 19, x >> 2))?;
            }
            274 => {
                check_signed(v.pc(), 21, &name("ADR_PREL_LO21"))?;
                insn(data, at, |w| adr_imm(w, v.pc()))?;
            }
            275 | 276 => {
                let x = (page(v.sa()) - page(v.place as i64)) >> 12;
                if r_type == 275 {
                    check_signed(x, 21, &name("ADR_PREL_PG_HI21"))?;
                }
                insn(data, at, |w| adr_imm(w, x))?;
            }
            277 => insn(data, at, |w| field(w, 10, 12, v.sa() & 0xFFF))?,
            278 | 284 | 285 | 286 | 299 => {
                let shift = match r_type {
                    278 => 0,
                    284 => 1,
                    285 => 2,
                    286 => 3,
                    _ => 4,
                };
                let lo = v.sa() & 0xFFF;
                check_align(lo, 1 << shift, &name("LDST_ABS_LO12_NC"))?;
                insn(data, at, |w| field(w, 10, 12, lo >> shift))?;
            }
            279 => {
                let x = branch(v);
                check_signed(x, 16, &name("TSTBR14"))?;
                insn(data, at, |w| field(w, 5, 14, x >> 2))?;
            }
            280 => {
                let x = branch(v);
                check_signed(x, 21, &name("CONDBR19"))?;
                insn(data, at, |w| field(w, 5, 19, x >> 2))?;
            }
            282 | 283 => {
                let x = branch(v);
                check_signed(x, 28, &name("JUMP26/CALL26"))?;
                insn(data, at, |w| field(w, 0, 26, x >> 2))?;
            }
            311 => {
                let x = (page(v.got_slot as i64) - page(v.place as i64)) >> 12;
                check_signed(x, 21, &name("ADR_GOT_PAGE"))?;
                insn(data, at, |w| adr_imm(w, x))?;
            }
            312 => {
                let lo = v.got_slot as i64 & 0xFFF;
                check_align(lo, 8, &name("LD64_GOT_LO12_NC"))?;
                insn(data, at, |w| field(w, 10, 12, lo >> 3))?;
            }
            t => return Err(format!("不支持的 aarch64 重定位类型 {t}")),
        }
        Ok(())
    }
}
