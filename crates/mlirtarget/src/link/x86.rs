//! x86-64 与 i386 的静态链接重定位。GOT 槽里放符号的绝对地址；x86-64 的 GOT 松弛见 `linker/got_relax.rs`。
//! `_GLOBAL_OFFSET_TABLE_` 同 lld 在 `.got.plt` 开头。

use super::arch::{check_either, check_signed, get, put};
use super::{LinkArch, RelocValue};
use crate::{I386, X86_64};

impl LinkArch for X86_64 {
    fn uses_got(&self, r_type: u32) -> bool {
        matches!(r_type, 9 | 41 | 42)
    }

    fn got_base_in_got_plt(&self) -> bool {
        true
    }

    fn trap_fill(&self) -> u8 {
        0xcc
    }

    fn apply(&self, r_type: u32, v: &RelocValue, data: &mut [u8], at: usize) -> Result<(), String> {
        let name = |n: &str| format!("R_X86_64_{n}");
        let got_pc = (v.got_slot as i64).wrapping_add(v.addend).wrapping_sub(v.place as i64);
        match r_type {
            0 => {}
            1 => put(data, at, 8, v.sa() as u64)?,
            2 | 4 => {
                check_signed(v.pc(), 32, &name("PC32/PLT32"))?;
                put(data, at, 4, v.pc() as u64)?;
            }
            9 | 41 | 42 => {
                check_signed(got_pc, 32, &name("GOTPCREL"))?;
                put(data, at, 4, got_pc as u64)?;
            }
            10 => {
                if !(0..1 << 32).contains(&v.sa()) {
                    return Err(format!("{}：值 {:#x} 超出 32 位无符号范围", name("32"), v.sa()));
                }
                put(data, at, 4, v.sa() as u64)?;
            }
            11 => {
                check_signed(v.sa(), 32, &name("32S"))?;
                put(data, at, 4, v.sa() as u64)?;
            }
            12 => {
                check_either(v.sa(), 16, &name("16"))?;
                put(data, at, 2, v.sa() as u64)?;
            }
            13 => {
                check_signed(v.pc(), 16, &name("PC16"))?;
                put(data, at, 2, v.pc() as u64)?;
            }
            14 => {
                check_either(v.sa(), 8, &name("8"))?;
                put(data, at, 1, v.sa() as u64)?;
            }
            15 => {
                check_signed(v.pc(), 8, &name("PC8"))?;
                put(data, at, 1, v.pc() as u64)?;
            }
            24 => put(data, at, 8, v.pc() as u64)?,
            t => return Err(format!("不支持的 x86-64 重定位类型 {t}")),
        }
        Ok(())
    }
}

impl LinkArch for I386 {
    fn uses_got(&self, r_type: u32) -> bool {
        matches!(r_type, 3 | 43)
    }

    fn uses_got_base(&self, r_type: u32) -> bool {
        // GOT32 / GOTOFF / GOTPC / GOT32X
        matches!(r_type, 3 | 9 | 10 | 43)
    }

    fn got_base_in_got_plt(&self) -> bool {
        true
    }

    fn trap_fill(&self) -> u8 {
        0xcc
    }

    fn implicit_addend(&self, r_type: u32, data: &[u8], at: usize) -> i64 {
        let n = match r_type {
            20 | 21 => 2,
            22 | 23 => 1,
            _ => 4,
        };
        let raw = get(data, at, n).unwrap_or(0);
        let sh = 64 - 8 * n as u32;
        ((raw << sh) as i64) >> sh
    }

    fn apply(&self, r_type: u32, v: &RelocValue, data: &mut [u8], at: usize) -> Result<(), String> {
        let name = |n: &str| format!("R_386_{n}");
        let w32 = |data: &mut [u8], x: i64| put(data, at, 4, x as u64);
        let got_off = (v.got_slot as i64).wrapping_add(v.addend).wrapping_sub(v.got as i64);
        match r_type {
            0 => {}
            1 => w32(data, v.sa())?,
            2 | 4 => w32(data, v.pc())?,
            3 => w32(data, got_off)?,
            9 => w32(data, v.sa().wrapping_sub(v.got as i64))?,
            10 => w32(data, (v.got as i64).wrapping_add(v.addend).wrapping_sub(v.place as i64))?,
            43 => {
                // 没有基址寄存器（ModRM 的 mod = 0、rm = 5）时是 GOT 槽的绝对地址，否则相对 GOT
                let modrm = at.checked_sub(1).and_then(|i| data.get(i)).copied().unwrap_or(0);
                let absolute = modrm >> 6 == 0 && modrm & 7 == 5;
                w32(data, if absolute { (v.got_slot as i64).wrapping_add(v.addend) } else { got_off })?;
            }
            20 => {
                check_either(v.sa(), 16, &name("16"))?;
                put(data, at, 2, v.sa() as u64)?;
            }
            21 => {
                check_signed(v.pc(), 16, &name("PC16"))?;
                put(data, at, 2, v.pc() as u64)?;
            }
            22 => {
                check_either(v.sa(), 8, &name("8"))?;
                put(data, at, 1, v.sa() as u64)?;
            }
            23 => {
                check_signed(v.pc(), 8, &name("PC8"))?;
                put(data, at, 1, v.pc() as u64)?;
            }
            t => return Err(format!("不支持的 i386 重定位类型 {t}")),
        }
        Ok(())
    }
}
