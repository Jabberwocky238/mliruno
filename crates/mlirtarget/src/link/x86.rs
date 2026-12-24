//! x86-64 与 i386 的静态链接重定位。GOT 槽里放符号的绝对地址；x86-64 的 GOT 松弛见 `linker/got_relax.rs`。
//! `_GLOBAL_OFFSET_TABLE_` 同 lld 在 `.got.plt` 开头。TLS 是 Variant 2；静态可执行文件里 GD / LD / IE / TLSDESC 都同 lld
//! 改写成 Local Exec（GD / LD 连同紧跟的 `__tls_get_addr` 调用一起改写）。

use super::arch::{RelocName, check_either, check_signed, get, put};
use super::{LinkArch, RelocValue, TlsBlock};
use crate::{I386, X86_64};

/// Variant 2：TLS 块在线程指针下面（同 lld 的 `getTlsTpOffset`）
fn tp_variant2(off: u64, tls: &TlsBlock) -> i64 {
    let align = tls.align.max(1);
    off.wrapping_sub(tls.memsz).wrapping_sub(tls.addr.wrapping_neg().wrapping_sub(tls.memsz) & (align - 1)) as i64
}

/// `data[at..]` 换成 `bytes`
fn patch(data: &mut [u8], at: usize, bytes: &[u8]) -> Result<(), String> {
    data.get_mut(at..at + bytes.len()).ok_or("TLS 改写越过节末尾")?.copy_from_slice(bytes);
    Ok(())
}

/// `at` 前第 `back` 个字节
fn byte_before(data: &[u8], at: usize, back: usize) -> Result<u8, String> {
    at.checked_sub(back).and_then(|i| data.get(i)).copied().ok_or_else(|| "TLS 改写越过节开头".to_string())
}

/// x86-64 IE → LE（lld 的 `relaxTlsIeToLe`）：`movq x@gottpoff(%rip), %reg` → `movq $x, %reg` 等
fn x86_64_ie_to_le(r_type: u32, data: &mut [u8], at: usize) -> Result<(), String> {
    let reg = byte_before(data, at, 1)? >> 3;
    match r_type {
        22 => {
            let inst = [byte_before(data, at, 3)?, byte_before(data, at, 2)?, byte_before(data, at, 1)?];
            let (op, modrm): ([u8; 2], u8) = match inst {
                [0x48, 0x03, 0x25] => ([0x48, 0x81], 0xC4),
                [0x4C, 0x03, 0x25] => ([0x49, 0x81], 0xC4),
                [0x4C, 0x03, _] => ([0x4D, 0x8D], 0x80 | reg << 3 | reg),
                [0x48, 0x03, _] => ([0x48, 0x8D], 0x80 | reg << 3 | reg),
                [0x4C, 0x8B, _] => ([0x49, 0xC7], 0xC0 | reg),
                [0x48, 0x8B, _] => ([0x48, 0xC7], 0xC0 | reg),
                _ => return Err("R_X86_64_GOTTPOFF 只能用在 MOVQ / ADDQ 上".into()),
            };
            patch(data, at - 3, &[op[0], op[1], modrm])?;
        }
        44 => {
            if byte_before(data, at, 4)? != 0xD5 {
                return Err("R_X86_64_CODE_4_GOTTPOFF 的前缀不对".into());
            }
            let rex = byte_before(data, at, 3)?;
            let op = match byte_before(data, at, 2)? {
                0x8B => 0xC7,
                0x03 => 0x81,
                _ => return Err("R_X86_64_CODE_4_GOTTPOFF 只能用在 MOVQ / ADDQ 上".into()),
            };
            patch(data, at - 3, &[(rex & !0x44) | (rex & 0x44) >> 2, op, 0xC0 | reg])?;
        }
        _ => {
            let b = |k| byte_before(data, at, k);
            if b(6)? != 0x62 {
                return Err("R_X86_64_CODE_6_GOTTPOFF 的前缀不对".into());
            }
            let ok = b(5)? & 0x47 == 0x44 && b(4)? & 0x87 == 0x84 && b(3)? & 0x14 != 0 && matches!(b(2)?, 1 | 3) && b(1)? & 0xC7 == 5;
            if !ok {
                return Err("R_X86_64_CODE_6_GOTTPOFF 只能用在带 NDD / NF 的 ADDQ 上".into());
            }
            let p0 = b(5)?;
            let mut np0 = p0;
            if p0 & 1 << 7 == 0 {
                np0 = (p0 | 1 << 7) & !(1 << 5);
            }
            if p0 & 1 << 4 == 0 {
                np0 = p0 | 1 << 4 | 1 << 3;
            }
            patch(data, at - 5, &[np0])?;
            patch(data, at - 2, &[0x81, 0xC0 | reg])?;
        }
    }
    Ok(())
}

impl LinkArch for X86_64 {
    fn got_relax(&self) -> bool {
        true
    }

    /// `R_X86_64_PLT32`
    fn is_call(&self, r_type: u32) -> bool {
        r_type == 4
    }

    fn uses_got(&self, r_type: u32) -> bool {
        matches!(r_type, 9 | 41 | 42)
    }

    fn tp_offset(&self, off: u64, tls: &TlsBlock) -> i64 {
        tp_variant2(off, tls)
    }

    /// TLSGD / TLSLD
    fn skips_next(&self, r_type: u32) -> bool {
        matches!(r_type, 19 | 20)
    }

    fn got_base_in_got_plt(&self) -> bool {
        true
    }

    fn trap_fill(&self) -> u8 {
        0xcc
    }

    fn apply(&self, r_type: u32, v: &RelocValue, data: &mut [u8], at: usize) -> Result<(), String> {
        let name = |n| RelocName("R_X86_64_", n);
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
            // ---- TLS ----
            // TPOFF32 / DTPOFF32（LD 改写后相对线程指针）
            21 | 23 => {
                check_signed(v.tpa(), 32, &name("TPOFF32/DTPOFF32"))?;
                put(data, at, 4, v.tpa() as u64)?;
            }
            17 | 18 => put(data, at, 8, v.tpa() as u64)?,
            // GOTTPOFF / CODE_4_GOTTPOFF / CODE_6_GOTTPOFF：IE → LE（原来相对 PC，补回加数里的 −4）
            22 | 44 | 50 => {
                x86_64_ie_to_le(r_type, data, at)?;
                put(data, at, 4, v.tpa().wrapping_add(4) as u64)?;
            }
            // TLSGD：`lea x@tlsgd(%rip), %rdi; call __tls_get_addr` → `mov %fs:0, %rax; lea x@tpoff(%rax), %rax`
            19 => {
                let at0 = at.checked_sub(4).ok_or("R_X86_64_TLSGD 越过节开头")?;
                patch(data, at0, &[0x64, 0x48, 0x8B, 0x04, 0x25, 0, 0, 0, 0, 0x48, 0x8D, 0x80, 0, 0, 0, 0])?;
                put(data, at + 8, 4, v.tpa().wrapping_add(4) as u64)?;
            }
            // TLSLD：`lea x@tlsld(%rip), %rdi; call __tls_get_addr` → `mov %fs:0, %rax`（前面补前缀）
            20 => {
                const INST: [u8; 12] = [0x66, 0x66, 0x66, 0x64, 0x48, 0x8B, 0x04, 0x25, 0, 0, 0, 0];
                let at0 = at.checked_sub(3).ok_or("R_X86_64_TLSLD 越过节开头")?;
                match (data.get(at + 4).copied(), data.get(at + 5).copied()) {
                    (Some(0xE8), _) => patch(data, at0, &INST)?,
                    (Some(0xFF), Some(0x15)) => {
                        data[at0] = 0x66;
                        patch(data, at0 + 1, &INST)?;
                    }
                    _ => return Err("R_X86_64_TLSLD 后面应是 R_X86_64_PLT32 或 R_X86_64_GOTPCRELX 的调用".into()),
                }
            }
            // GOTPC32_TLSDESC：`lea x@tlsdesc(%rip), %reg` → `mov $x@tpoff, %reg`
            34 | 45 => {
                let (b3, b2, b1) = (byte_before(data, at, 3)?, byte_before(data, at, 2)?, byte_before(data, at, 1)?);
                if b3 & 0xFB != 0x48 || b2 != 0x8D || b1 & 0xC7 != 0x05 {
                    return Err("R_X86_64_GOTPC32_TLSDESC 只能用在 leaq x@tlsdesc(%rip), %REG 上".into());
                }
                let rex = if r_type == 34 { 0x48 | (b3 >> 2) & 1 } else { (b3 & !0x44) | (b3 & 0x44) >> 2 };
                patch(data, at - 3, &[rex, 0xC7, 0xC0 | (b1 >> 3) & 7])?;
                put(data, at, 4, v.tpa().wrapping_add(4) as u64)?;
            }
            // TLSDESC_CALL：`call *x@tlsdesc(%rax)` → `xchg %ax, %ax`
            35 => patch(data, at, &[0x66, 0x90])?,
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
        // GOT32 / GOTOFF / GOTPC / GOT32X，以及 TLS 的 GOTIE / GD / LDM / GOTDESC（松弛后仍要 `.got.plt`，同 lld 的 hasGotPltOffRel）
        matches!(r_type, 3 | 9 | 10 | 43 | 16 | 18 | 19 | 39)
    }

    fn tp_offset(&self, off: u64, tls: &TlsBlock) -> i64 {
        tp_variant2(off, tls)
    }

    /// TLS_GD / TLS_LDM
    fn skips_next(&self, r_type: u32) -> bool {
        matches!(r_type, 18 | 19)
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
        let name = |n| RelocName("R_386_", n);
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
            // ---- TLS（值都按 32 位截断，同 lld 的 SignExtend64(…, 32)）----
            // TLS_LE / TLS_LDO_32（LD 改写后相对线程指针）
            17 | 32 => w32(data, v.tpa())?,
            // TLS_LE_32：负的偏移
            34 => w32(data, v.addend.wrapping_sub(v.tp))?,
            // TLS_IE / TLS_GOTIE：IE → LE
            15 | 16 => {
                let (b2, b1) = (byte_before(data, at, 2)?, byte_before(data, at, 1)?);
                let reg = (b1 >> 3) & 7;
                if r_type == 15 && b1 == 0xA1 {
                    patch(data, at - 1, &[0xB8])?;
                } else if b2 == 0x8B {
                    patch(data, at - 2, &[0xC7, 0xC0 | reg])?;
                } else if r_type == 15 {
                    patch(data, at - 2, &[0x81, 0xC0 | reg])?;
                } else {
                    patch(data, at - 2, &[0x8D, 0x80 | reg << 3 | reg])?;
                }
                w32(data, v.tpa())?;
            }
            // TLS_GD：`leal x@tlsgd(…), %eax; call ___tls_get_addr` → `movl %gs:0, %eax; subl $x@ntpoff, %eax`
            18 => {
                let back = if byte_before(data, at, 2)? == 0x04 { 3 } else { 2 };
                let w = at - back;
                patch(data, w, &[0x65, 0xA1, 0, 0, 0, 0, 0x81, 0xE8, 0, 0, 0, 0])?;
                put(data, w + 8, 4, v.addend.wrapping_sub(v.tp) as u64)?;
            }
            // TLS_LDM：`leal x@tlsldm(%reg), %eax; call ___tls_get_addr` → `movl %gs:0, %eax` 加填充
            19 => {
                let w = at.checked_sub(2).ok_or("R_386_TLS_LDM 越过节开头")?;
                if data.get(at + 4) == Some(&0xE8) {
                    patch(data, w, &[0x65, 0xA1, 0, 0, 0, 0, 0x90, 0x8D, 0x74, 0x26, 0x00])?;
                } else {
                    patch(data, w, &[0x65, 0xA1, 0, 0, 0, 0, 0x8D, 0xB6, 0, 0, 0, 0])?;
                }
            }
            // TLS_GOTDESC：`leal x@tlsdesc(%ebx), %eax` → `leal x@ntpoff, %eax`
            39 => {
                if (byte_before(data, at, 2)?, byte_before(data, at, 1)?) != (0x8D, 0x83) {
                    return Err("R_386_TLS_GOTDESC 只能用在 leal x@tlsdesc(%ebx), %eax 上".into());
                }
                patch(data, at - 1, &[0x05])?;
                w32(data, v.tpa())?;
            }
            // TLS_DESC_CALL：`call *x@tlsdesc(%eax)` → `xchg %ax, %ax`
            40 => patch(data, at, &[0x66, 0x90])?,
            t => return Err(format!("不支持的 i386 重定位类型 {t}")),
        }
        Ok(())
    }
}
