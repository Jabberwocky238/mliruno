//! RISC-V 的静态链接重定位。松弛（删字节、换指令）在 `linker/relax.rs` 里先做完，这里 `R_RISCV_RELAX` / `R_RISCV_ALIGN`
//! 不用再管；松弛出的内部类型 `R_RISCV_X0REL_I` / `_S` 把低 12 位改成相对 x0。
//!
//! TLS（Variant 1，同 lld）：静态可执行文件里 IE、GD 不松弛，各用 GOT 项（IE 一槽放线程指针偏移，GD 两槽放 1 与
//! DTPREL）；TLSDESC 改写成 Local Exec（`lui` / `addi`，值小时只剩一条 `addi`）。松弛删掉的 TLSDESC 高位部分换成内部类型
//! `R_RISCV_TLSDESC_HI20_GONE`：仍给低位部分提供值，自己不再写。

use super::arch::{RelocName, check_signed, get, insn, put};
use super::linker::{R_RISCV_TLSDESC_HI20_GONE, R_RISCV_X0REL_I, R_RISCV_X0REL_S};
use super::{LinkArch, RelocValue, TlsGot};
use crate::Riscv;

const NOP: u64 = 0x0000_0013;
const A0: u32 = 10;

/// 有符号 12 位
fn fits12(v: i64) -> bool {
    (-0x800..0x800).contains(&v)
}

/// `auipc` / `lui` 的高 20 位与配对的低 12 位：v = hi·4096 + lo，lo 为有符号 12 位
fn hi_lo(v: i64) -> (u32, u32) {
    let hi = (v.wrapping_add(0x800) >> 12) as u32 & 0xF_FFFF;
    (hi, v as u32 & 0xFFF)
}

fn check_hi20(v: i64, what: &impl core::fmt::Display) -> Result<(), String> {
    if (-(1i64 << 31) - 0x800..(1i64 << 31) - 0x800).contains(&v) { Ok(()) } else { Err(format!("{what}：值 {v:#x} 超出 ±2GiB")) }
}

fn u_type(w: u32, hi: u32) -> u32 {
    (w & 0xFFF) | hi << 12
}

fn i_type(w: u32, lo: u32) -> u32 {
    (w & 0xF_FFFF) | (lo & 0xFFF) << 20
}

fn s_type(w: u32, lo: u32) -> u32 {
    (w & !(0x7F << 25 | 0x1F << 7)) | (lo >> 5 & 0x7F) << 25 | (lo & 0x1F) << 7
}

fn b_type(w: u32, off: i64) -> u32 {
    let o = off as u32;
    (w & !(0x7F << 25 | 0x1F << 7)) | (o >> 12 & 1) << 31 | (o >> 5 & 0x3F) << 25 | (o >> 1 & 0xF) << 8 | (o >> 11 & 1) << 7
}

fn j_type(w: u32, off: i64) -> u32 {
    let o = off as u32;
    (w & 0xFFF) | (o >> 20 & 1) << 31 | (o >> 1 & 0x3FF) << 21 | (o >> 11 & 1) << 20 | (o >> 12 & 0xFF) << 12
}

fn cb_type(w: u16, off: i64) -> u16 {
    let o = off as u16;
    (w & !(0x7 << 10 | 0x1F << 2)) | (o >> 8 & 1) << 12 | (o >> 3 & 3) << 10 | (o >> 6 & 3) << 5 | (o >> 1 & 3) << 3 | (o >> 5 & 1) << 2
}

fn cj_type(w: u16, off: i64) -> u16 {
    let o = off as u16;
    let imm = (o >> 11 & 1) << 10 | (o >> 4 & 1) << 9 | (o >> 8 & 3) << 7 | (o >> 10 & 1) << 6 | (o >> 6 & 1) << 5 | (o >> 7 & 1) << 4 | (o >> 1 & 7) << 1 | (o >> 5 & 1);
    (w & !(0x7FF << 2)) | imm << 2
}

impl LinkArch for Riscv {
    fn linker_relax(&self) -> bool {
        true
    }

    fn riscv_attributes(&self) -> bool {
        true
    }

    /// `R_RISCV_JAL` / `CALL` / `CALL_PLT`
    fn is_call(&self, r_type: u32) -> bool {
        matches!(r_type, 17..=19)
    }

    /// `R_RISCV_NONE` / `ALIGN` / `RELAX`
    fn jit_ignored(&self) -> &[u32] {
        &[0, 43, 51]
    }

    fn base_address(&self) -> u64 {
        0x1_0000
    }

    fn got_header(&self) -> u64 {
        1
    }

    fn uses_got(&self, r_type: u32) -> bool {
        r_type == 20
    }

    /// TLS_GOT_HI20：IE；TLS_GD_HI20：GD
    fn tls_got(&self, r_type: u32) -> Option<TlsGot> {
        match r_type {
            21 => Some(TlsGot::Ie),
            22 => Some(TlsGot::Gd),
            _ => None,
        }
    }

    fn dtp_offset(&self) -> u64 {
        0x800
    }

    fn hi_value(&self, r_type: u32, v: &RelocValue) -> Option<i64> {
        match r_type {
            23 => Some(v.pc()),
            20..=22 => Some(v.got_pc()),
            // TLSDESC_HI20 → LE：值是线程指针偏移
            62 | R_RISCV_TLSDESC_HI20_GONE => Some(v.tpa()),
            _ => None,
        }
    }

    /// PCREL_LO12_I / _S，以及 TLSDESC 的 LOAD_LO12 / ADD_LO12 / CALL（都指向高位部分所在的标号）
    fn is_lo_part(&self, r_type: u32) -> bool {
        matches!(r_type, 24 | 25 | 63..=65)
    }

    fn apply(&self, r_type: u32, v: &RelocValue, data: &mut [u8], at: usize) -> Result<(), String> {
        let name = |n| RelocName("R_RISCV_", n);
        let add = |data: &mut [u8], n: usize, x: i64| -> Result<(), String> {
            let old = get(data, at, n)?;
            put(data, at, n, old.wrapping_add(x as u64))
        };
        match r_type {
            0 | 43 | 51 => {}
            1 => put(data, at, 4, v.sa() as u64)?,
            2 => put(data, at, 8, v.sa() as u64)?,
            16 => {
                check_signed(v.pc(), 13, &name("BRANCH"))?;
                insn(data, at, |w| b_type(w, v.pc()))?;
            }
            17 => {
                check_signed(v.pc(), 21, &name("JAL"))?;
                insn(data, at, |w| j_type(w, v.pc()))?;
            }
            18 | 19 => {
                check_hi20(v.pc(), &name("CALL"))?;
                let (hi, lo) = hi_lo(v.pc());
                insn(data, at, |w| u_type(w, hi))?;
                insn(data, at + 4, |w| i_type(w, lo))?;
            }
            20..=23 => {
                let x = self.hi_value(r_type, v).expect("高位部分");
                check_hi20(x, &name("PCREL_HI20/GOT_HI20"))?;
                insn(data, at, |w| u_type(w, hi_lo(x).0))?;
            }
            // ---- TLS ----
            8 => put(data, at, 4, v.sa().wrapping_sub(0x800) as u64)?,
            9 => put(data, at, 8, v.sa().wrapping_sub(0x800) as u64)?,
            10 => put(data, at, 4, v.tpa() as u64)?,
            11 => put(data, at, 8, v.tpa() as u64)?,
            29 => {
                check_hi20(v.tpa(), &name("TPREL_HI20"))?;
                insn(data, at, |w| u_type(w, hi_lo(v.tpa()).0))?;
            }
            30 => insn(data, at, |w| i_type(w, hi_lo(v.tpa()).1))?,
            31 => insn(data, at, |w| s_type(w, hi_lo(v.tpa()).1))?,
            32 | R_RISCV_TLSDESC_HI20_GONE => {}
            // TLSDESC → LE（lld 的 tlsdescToLe）：`auipc`、`ld` 成 nop；`addi a0, a0, lo` 前的 `lui a0, hi`，值小时 nop 掉
            62 | 63 => put(data, at, 4, NOP)?,
            64 => {
                let x = v.hi;
                let w = if fits12(x) { NOP } else { u64::from(u_type(0x37 | A0 << 7, hi_lo(x).0)) };
                put(data, at, 4, w)?;
            }
            65 => {
                let x = v.hi;
                let rs1 = if fits12(x) { 0 } else { A0 };
                put(data, at, 4, u64::from(i_type(0x13 | A0 << 7 | rs1 << 15, hi_lo(x).1)))?;
            }
            24 => insn(data, at, |w| i_type(w, hi_lo(v.hi).1))?,
            25 => insn(data, at, |w| s_type(w, hi_lo(v.hi).1))?,
            26 => {
                check_hi20(v.sa(), &name("HI20"))?;
                insn(data, at, |w| u_type(w, hi_lo(v.sa()).0))?;
            }
            27 => insn(data, at, |w| i_type(w, hi_lo(v.sa()).1))?,
            28 => insn(data, at, |w| s_type(w, hi_lo(v.sa()).1))?,
            33 => add(data, 1, v.sa())?,
            34 => add(data, 2, v.sa())?,
            35 => add(data, 4, v.sa())?,
            36 => add(data, 8, v.sa())?,
            37 => add(data, 1, v.sa().wrapping_neg())?,
            38 => add(data, 2, v.sa().wrapping_neg())?,
            39 => add(data, 4, v.sa().wrapping_neg())?,
            40 => add(data, 8, v.sa().wrapping_neg())?,
            44 => {
                check_signed(v.pc(), 9, &name("RVC_BRANCH"))?;
                let w = get(data, at, 2)? as u16;
                put(data, at, 2, u64::from(cb_type(w, v.pc())))?;
            }
            45 => {
                check_signed(v.pc(), 12, &name("RVC_JUMP"))?;
                let w = get(data, at, 2)? as u16;
                put(data, at, 2, u64::from(cj_type(w, v.pc())))?;
            }
            52 => {
                let old = get(data, at, 1)?;
                put(data, at, 1, (old & 0xC0) | (old.wrapping_sub(v.sa() as u64) & 0x3F))?;
            }
            53 => {
                let old = get(data, at, 1)?;
                put(data, at, 1, (old & 0xC0) | (v.sa() as u64 & 0x3F))?;
            }
            54 => put(data, at, 1, v.sa() as u64)?,
            55 => put(data, at, 2, v.sa() as u64)?,
            56 => put(data, at, 4, v.sa() as u64)?,
            57 => {
                check_signed(v.pc(), 32, &name("32_PCREL"))?;
                put(data, at, 4, v.pc() as u64)?;
            }
            R_RISCV_X0REL_I | R_RISCV_X0REL_S => {
                check_signed(v.sa(), 12, &name("LO12（松弛成相对 x0）"))?;
                let lo = v.sa() as u32 & 0xFFF;
                insn(data, at, |w| {
                    let w = w & !(0x1F << 15);
                    if r_type == R_RISCV_X0REL_I { i_type(w, lo) } else { s_type(w, lo) }
                })?;
            }
            t => return Err(format!("不支持的 RISC-V 重定位类型 {t}")),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 各种立即数格式：与 llvm-mc 的编码对照（`beq x0, x0, 16`、`jal x0, -2048`、`c.beqz a0, 34`、`c.j -1024`）
    #[test]
    fn immediate_formats() {
        assert_eq!(b_type(0x0000_0063, 16), 0x0000_0863);
        assert_eq!(j_type(0x0000_006F, -2048), 0x801F_F06F);
        assert_eq!(cb_type(0xC101, 34), 0xC10D);
        assert_eq!(cj_type(0xA001, -1024), 0xB101);
        assert_eq!(hi_lo(0x1234_5FFF), (0x12346, 0xFFF));
    }
}
