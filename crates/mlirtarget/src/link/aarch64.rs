//! AArch64 的静态链接重定位（AAELF64）。只支持小端。

use super::arch::{RelocName, check_align, check_either, check_signed, get, insn, put};
use super::{LinkArch, RelocValue, TlsBlock};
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

/// `v` 放得进 `bits` 位无符号数（lld 的 `checkUInt`，按 64 位无符号看）
fn check_unsigned(v: i64, bits: u32, what: &impl core::fmt::Display) -> Result<(), String> {
    if (v as u64) >> bits == 0 { Ok(()) } else { Err(format!("{what}：值 {v:#x} 超出 {bits} 位无符号范围")) }
}

/// `movz` / `movn` / `movk` 的 16 位立即数（有符号的值：`movz` / `movn` 按符号互换，同 lld 的 `writeSMovWImm`）
fn smovw(w: u32, imm: u32) -> u32 {
    let (mut w, mut imm) = (w, imm);
    if w & 1 << 29 == 0 {
        if imm & 0x1_0000 != 0 {
            imm ^= 0xFFFF;
            w &= !(1 << 30);
        } else {
            w |= 1 << 30;
        }
    }
    w | (imm & 0xFFFF) << 5
}

const NOP: u64 = 0xD503_201F;

impl LinkArch for Aarch64 {
    fn adrp_relax(&self) -> bool {
        true
    }

    /// `R_AARCH64_JUMP26` / `CALL26`
    fn is_call(&self, r_type: u32) -> bool {
        matches!(r_type, 282 | 283)
    }

    /// Variant 1，线程指针后有 16 字节的间隙
    fn tp_offset(&self, off: u64, tls: &TlsBlock) -> i64 {
        off.wrapping_add(16).wrapping_add(tls.addr.wrapping_sub(16) & (tls.align.max(1) - 1)) as i64
    }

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
        let name = |n| RelocName("R_AARCH64_", n);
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
            // ---- TLS（静态可执行文件：都松弛成 Local Exec，同 lld）----
            // TLSLE_ADD_TPREL_HI12：高 12 位为 0 且是 `add xd, xd, #…` 时开着松弛改成 nop
            0x225 => {
                let x = v.tpa();
                check_unsigned(x, 24, &name("TLSLE_ADD_TPREL_HI12"))?;
                let w = get(data, at, 4)? as u32;
                if v.relax && x >> 12 == 0 && w & 1 << 31 != 0 && w & 0x1F == (w >> 5) & 0x1F {
                    put(data, at, 4, NOP)?;
                } else {
                    insn(data, at, |w| field(w, 10, 12, x >> 12))?;
                }
            }
            0x227 => insn(data, at, |w| field(w, 10, 12, v.tpa()))?,
            // TLSLE_LDST{8,16,32,64,128}_TPREL_LO12_NC
            0x229 | 0x22B | 0x22D | 0x22F | 0x23B => {
                let shift = match r_type {
                    0x229 => 0,
                    0x22B => 1,
                    0x22D => 2,
                    0x22F => 3,
                    _ => 4,
                };
                let x = v.tpa();
                check_align(x, 1 << shift, &name("TLSLE_LDST_TPREL_LO12_NC"))?;
                insn(data, at, |w| field(w, 10, 12, (x & 0xFFF) >> shift))?;
            }
            // TLSLE_MOVW_TPREL_G2 / G1 / G1_NC / G0 / G0_NC
            0x220..=0x224 => {
                let x = v.tpa();
                let (shift, bits) = match r_type {
                    0x220 => (32, Some(49)),
                    0x221 => (16, Some(33)),
                    0x222 => (16, None),
                    0x223 => (0, Some(17)),
                    _ => (0, None),
                };
                if let Some(b) = bits {
                    check_signed(x, b, &name("TLSLE_MOVW_TPREL"))?;
                }
                insn(data, at, |w| smovw(w, (x >> shift) as u32))?;
            }
            // TLSIE_ADR_GOTTPREL_PAGE21 / LD64_GOTTPREL_LO12_NC → movz / movk（IE → LE）
            0x21D | 0x21E => {
                let x = v.tpa();
                check_unsigned(x, 32, &name("TLSIE"))?;
                let reg = get(data, at, 4)? & 0x1F;
                let w = if r_type == 0x21D { 0xD2A0_0000 | reg | ((x as u64 >> 16) & 0xFFFF) << 5 } else { 0xF280_0000 | reg | (x as u64 & 0xFFFF) << 5 };
                put(data, at, 4, w)?;
            }
            // TLSDESC → LE：movz x0, #hi, lsl #16；movk x0, #lo；其余 nop
            0x232 | 0x233 | 0x234 | 0x239 => {
                let x = v.tpa();
                check_unsigned(x, 32, &name("TLSDESC"))?;
                let w = match r_type {
                    0x232 => 0xD2A0_0000 | ((x as u64 >> 16) & 0xFFFF) << 5,
                    0x233 => 0xF280_0000 | (x as u64 & 0xFFFF) << 5,
                    _ => NOP,
                };
                put(data, at, 4, w)?;
            }
            t => return Err(format!("不支持的 aarch64 重定位类型 {t}")),
        }
        Ok(())
    }
}
