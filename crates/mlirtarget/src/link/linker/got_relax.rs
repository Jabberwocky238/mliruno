//! x86-64 的 GOT 松弛（同 lld 的 `X86_64::adjustGotPcExpr` / `relaxGot`，静态链接即非 PIC）。
//!
//! 只松弛 `R_X86_64_GOTPCRELX` / `R_X86_64_REX_GOTPCRELX`、addend 为 −4、符号在本模块定义（不是绝对符号、TLS、ifunc）的：
//! - `mov foo@GOTPCREL(%rip), %reg` → `lea foo(%rip), %reg`；
//! - `call *foo@GOTPCREL(%rip)` → `addr32 call foo`，`jmp *foo@GOTPCREL(%rip)` → `jmp foo; nop`；
//! - 只有带 REX 前缀的（`REX_GOTPCRELX`）：`test` / `adc` / `add` / `and` / `cmp` / `or` / `sbb` / `sub` / `xor` 改成立即数形式（值为符号的绝对地址）。
//!
//! 松弛了的重定位不占 GOT 槽；前两种（相对 PC）同 lld 仍保留 `.got`（lld 的 `hasGotOffRel`）。
//! lld 在最高地址超过 2^31 时会把溢出的改回经 GOT（`relaxOnce`），这里改成报错。

use super::{Def, Session};
use crate::elf::{SHN_ABS, STB_LOCAL, STT_TLS};
use crate::{ElfRel as Rel, ElfSymbol};
use crate::link::arch::{check_signed, put};

const EM_X86_64: u16 = 62;
const STT_GNU_IFUNC: u8 = 10;
const R_X86_64_GOTPCRELX: u32 = 41;
const R_X86_64_REX_GOTPCRELX: u32 = 42;

/// 一条 GOT 重定位松弛成什么
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GotRelax {
    /// 相对 PC（lld 的 `R_RELAX_GOT_PC`）
    Pc,
    /// 绝对地址的立即数（lld 的 `R_RELAX_GOT_PC_NOPIC`）
    Abs,
}

/// 链接器提供的符号（见 `Session::finish`；在 lld 里都是相对某个节定义的，可以松弛）
const PROVIDED: [&str; 17] = [
    "__preinit_array_start", "__preinit_array_end", "__init_array_start", "__init_array_end", "__fini_array_start", "__fini_array_end",
    "_GLOBAL_OFFSET_TABLE_", "__global_pointer$", "__ehdr_start", "__executable_start", "_etext", "etext", "_edata", "edata", "_end",
    "end", "__bss_start",
];

impl Session<'_> {
    /// 第 `fi` 个文件的第 `idx` 个符号在本模块定义、不是绝对符号 / TLS / ifunc（lld 的 `!isPreemptible && !isGnuIFunc && !isAbsoluteOrTls`）
    pub(super) fn relaxable_symbol(&self, fi: usize, idx: u32) -> bool {
        let Some(s) = self.files[fi].symbols().get(idx as usize) else { return false };
        let ok = |s: &ElfSymbol| s.defined() && s.shndx != SHN_ABS && s.kind != STT_TLS && s.kind != STT_GNU_IFUNC;
        if s.bind == STB_LOCAL {
            return ok(s);
        }
        match self.globals.get(&s.name) {
            Some(&Def::Sym { file, sym, .. }) => ok(&self.files[file].symbols()[sym]),
            Some(Def::Common { .. }) => true,
            None => PROVIDED.contains(&s.name.as_str()),
        }
    }

    /// 第 `fi` 个文件第 `si` 节的重定位 `r` 怎样松弛；不松弛为 `None`
    pub(super) fn got_relax(&self, fi: usize, si: usize, r: &Rel) -> Option<GotRelax> {
        if !self.relax || self.arch.machine() != EM_X86_64 || !matches!(r.r_type, R_X86_64_GOTPCRELX | R_X86_64_REX_GOTPCRELX) || r.addend != Some(-4) {
            return None;
        }
        let at = r.offset as usize;
        let data = self.files[fi].bytes(si);
        if at < 3 || at + 4 > data.len() || !self.relaxable_symbol(fi, r.sym) {
            return None;
        }
        let (op, modrm) = (data[at - 2], data[at - 1]);
        if op == 0x8b || (op == 0xff && (modrm == 0x15 || modrm == 0x25)) {
            Some(GotRelax::Pc)
        } else if r.r_type == R_X86_64_GOTPCRELX {
            None
        } else {
            Some(GotRelax::Abs)
        }
    }
}

/// 改写 `data[at - 3..at + 4]` 的指令并填值；`sa` 为 S + A（A = −4），`place` 为 P
pub(super) fn apply_got_relax(kind: GotRelax, sa: i64, place: u64, data: &mut [u8], at: usize) -> Result<(), String> {
    let what = "R_X86_64_GOTPCRELX（松弛）";
    let (op, modrm) = (data[at - 2], data[at - 1]);
    match kind {
        GotRelax::Pc => {
            let val = sa.wrapping_sub(place as i64);
            check_signed(val, 32, what)?;
            if op == 0x8b {
                data[at - 2] = 0x8d;
                put(data, at, 4, val as u64)
            } else if modrm == 0x15 {
                data[at - 2] = 0x67;
                data[at - 1] = 0xe8;
                put(data, at, 4, val as u64)
            } else {
                data[at - 2] = 0xe9;
                data[at + 3] = 0x90;
                put(data, at - 1, 4, val.wrapping_add(1) as u64)
            }
        }
        GotRelax::Abs => {
            // 相对 PC 改成绝对，补回原先的 −4
            let val = sa.wrapping_add(4);
            check_signed(val, 32, what)?;
            let rex = data[at - 3];
            if op == 0x85 {
                data[at - 1] = 0xc0 | (modrm & 0x38) >> 3;
                data[at - 2] = 0xf7;
            } else {
                data[at - 1] = 0xc0 | (modrm & 0x38) >> 3 | (op & 0x3c);
                data[at - 2] = 0x81;
            }
            data[at - 3] = (rex & !0x4) | (rex & 0x4) >> 2;
            put(data, at, 4, val as u64)
        }
    }
}
