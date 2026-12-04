//! ELF relocatable objects (`ET_REL`, LLVM's `ELFObjectWriter`): ELF32 for i686, MIPS o32 and
//! RV32, ELF64 for x86-64, AArch64 and MIPS n64; REL where the psABI has implicit addends (i386,
//! o32), RELA elsewhere. Sections: `.text`, `.data`, `.rodata`, `.bss`, `.tdata`, `.tbss`,
//! `.init_array`, `.fini_array` (those that have anything), their relocations, `.symtab`,
//! `.strtab`, `.shstrtab` and an empty `.note.GNU-stack` (no executable stack).
//!
//! A symbol's address in code is direct where the object defines the symbol and through the GOT
//! where it does not (`AdrpLdr`, `GotPcRel`), as a linker relaxes it.

use alloc::format;
use alloc::vec::Vec;

use crate::ir::Error;
use crate::codegen::{Linkage, RelocKind};

use super::{Arch, Kind, Obj, Put, Strings, Target};

const EM_386: u16 = 3;
const EM_MIPS: u16 = 8;
const EM_X86_64: u16 = 62;
const EM_AARCH64: u16 = 183;
const EM_RISCV: u16 = 243;

const EF_MIPS_NOREORDER: u32 = 0x1;
const EF_MIPS_CPIC: u32 = 0x4;
const EF_MIPS_ABI_O32: u32 = 0x1000;
const EF_MIPS_ARCH_32R2: u32 = 0x7000_0000;
const EF_MIPS_ARCH_64R2: u32 = 0x8000_0000;

const SHT_PROGBITS: u32 = 1;
const SHT_SYMTAB: u32 = 2;
const SHT_STRTAB: u32 = 3;
const SHT_RELA: u32 = 4;
const SHT_NOBITS: u32 = 8;
const SHT_REL: u32 = 9;
const SHT_INIT_ARRAY: u32 = 14;
const SHT_FINI_ARRAY: u32 = 15;
const SHF_WRITE: u64 = 0x1;
const SHF_ALLOC: u64 = 0x2;
const SHF_EXECINSTR: u64 = 0x4;
const SHF_INFO_LINK: u64 = 0x40;
const SHF_TLS: u64 = 0x400;

const STB_LOCAL: u8 = 0;
const STB_GLOBAL: u8 = 1;
const STB_WEAK: u8 = 2;
const STT_NOTYPE: u8 = 0;
const STT_OBJECT: u8 = 1;
const STT_FUNC: u8 = 2;
const STT_SECTION: u8 = 3;
const STT_TLS: u8 = 6;

/// One relocation record: where, its type, its addend.
struct Rel {
    offset: u64,
    symbol: u32,
    ty: u32,
    addend: i64,
}

/// A section's header fields: (name, type, flags, offset, size, link, info, align, entsize).
type Header = (u32, u32, u64, usize, usize, u32, u32, u64, u64);

pub(super) fn write(target: Target, obj: &Obj) -> Result<Vec<u8>, Error> {
    let elf64 = target.word() == 8;
    let rela = !matches!(target.arch, Arch::X86 | Arch::Mips32);
    let (machine, flags) = match target.arch {
        Arch::X86_64 => (EM_X86_64, 0),
        Arch::AArch64 => (EM_AARCH64, 0),
        Arch::X86 => (EM_386, 0),
        // Non-PIC code that calls through `$t9` (`-mno-shared`): what links into an executable.
        Arch::Mips32 => (EM_MIPS, EF_MIPS_NOREORDER | EF_MIPS_CPIC | EF_MIPS_ABI_O32 | EF_MIPS_ARCH_32R2),
        Arch::Mips64 => (EM_MIPS, EF_MIPS_NOREORDER | EF_MIPS_CPIC | EF_MIPS_ARCH_64R2),
        // RV32I, soft-float ilp32, no compressed instructions.
        Arch::Riscv32 => (EM_RISCV, 0),
    };
    let nsec = obj.sections.len();
    // Section header indices: null, the content sections, then each one's relocations.
    let shndx = |i: usize| (1 + i) as u16;

    // Symbols: the null one, a section symbol for each section, the local symbols, the rest.
    let mut order: Vec<usize> = (0..obj.symbols.len()).collect();
    order.sort_by_key(|&i| (obj.symbols[i].linkage != Linkage::Local || obj.symbols[i].defined.is_none(), i));
    let nlocal = obj.symbols.iter().filter(|s| s.linkage == Linkage::Local && s.defined.is_some()).count();
    let first_global = (1 + nsec + nlocal) as u32;
    let mut index = alloc::vec![0u32; obj.symbols.len()];
    for (k, &i) in order.iter().enumerate() {
        index[i] = (1 + nsec + k) as u32;
    }

    let mut contents: Vec<Vec<u8>> = obj.sections.iter().map(|s| s.bytes.clone()).collect();
    let mut rels: Vec<Vec<Rel>> = (0..nsec).map(|_| Vec::new()).collect();
    for (si, sec) in obj.sections.iter().enumerate() {
        let code = &mut contents[si];
        for r in &sec.relocs {
            let at = r.offset;
            let sym = index[r.symbol];
            let one = |ty: u32, addend: i64| Rel { offset: at, symbol: sym, ty, addend };
            let defined = obj.defined(r.symbol);
            let unsupported = || Error(format!("a {:?} relocation in ELF for {:?}", r.kind, target.arch));
            // an implicit addend goes in the bytes
            let inplace = |code: &mut Vec<u8>, n: usize, v: i64| {
                let b = v.to_le_bytes();
                code[at as usize..at as usize + n].copy_from_slice(&b[..n]);
            };
            let list = &mut rels[si];
            match (target.arch, r.kind) {
                (Arch::X86_64, RelocKind::Abs64) => list.push(one(1, r.addend)), // R_X86_64_64
                (Arch::X86_64, RelocKind::Abs32) => list.push(one(10, r.addend)), // R_X86_64_32
                (Arch::X86_64, RelocKind::Rel32) => list.push(one(4, -4)),        // R_X86_64_PLT32
                (Arch::X86_64, RelocKind::GotPcRel) if defined => {
                    code[at as usize - 2] = 0x8d; // `mov` made `lea`
                    list.push(one(2, -4)); // R_X86_64_PC32
                }
                (Arch::X86_64, RelocKind::GotPcRel) => list.push(one(42, -4)), // R_X86_64_REX_GOTPCRELX
                (Arch::AArch64, RelocKind::Abs64) => list.push(one(257, r.addend)), // R_AARCH64_ABS64
                (Arch::AArch64, RelocKind::Branch26) => list.push(one(283, 0)),     // R_AARCH64_CALL26
                (Arch::AArch64, RelocKind::AdrpLdr) if defined => {
                    ldr_to_add(code, at as usize + 4);
                    list.push(one(275, 0)); // R_AARCH64_ADR_PREL_PG_HI21
                    list.push(Rel { offset: at + 4, ..one(277, 0) }); // R_AARCH64_ADD_ABS_LO12_NC
                }
                (Arch::AArch64, RelocKind::AdrpLdr) => {
                    list.push(one(311, 0)); // R_AARCH64_ADR_GOT_PAGE
                    list.push(Rel { offset: at + 4, ..one(312, 0) }); // R_AARCH64_LD64_GOT_LO12_NC
                }
                (Arch::AArch64, RelocKind::Tls) => {
                    list.push(one(549, 0)); // R_AARCH64_TLSLE_ADD_TPREL_HI12
                    list.push(Rel { offset: at + 4, ..one(551, 0) }); // R_AARCH64_TLSLE_ADD_TPREL_LO12_NC
                }
                (Arch::X86_64, RelocKind::Tls) => list.push(one(23, 0)), // R_X86_64_TPOFF32
                (Arch::X86, RelocKind::Tls) => list.push(one(17, 0)),    // R_386_TLS_LE
                (Arch::Mips32 | Arch::Mips64, RelocKind::Tls) => {
                    list.push(one(49, 0)); // R_MIPS_TLS_TPREL_HI16
                    list.push(Rel { offset: at + 4, ..one(50, 0) }); // R_MIPS_TLS_TPREL_LO16
                }
                (Arch::Riscv32, RelocKind::Tls) => {
                    list.push(one(29, 0)); // R_RISCV_TPREL_HI20
                    list.push(Rel { offset: at + 4, ..one(31, 0) }); // R_RISCV_TPREL_LO12_I
                }
                (Arch::X86, RelocKind::Abs32) => {
                    inplace(code, 4, r.addend);
                    list.push(one(1, 0)); // R_386_32
                }
                (Arch::X86, RelocKind::Rel32) => {
                    // R_386_PC32, its addend (from the field's end) in place.
                    inplace(code, 4, -4);
                    list.push(one(2, 0));
                }
                (Arch::Mips32, RelocKind::Abs32) => {
                    inplace(code, 4, r.addend);
                    list.push(one(2, 0)); // R_MIPS_32
                }
                (Arch::Mips32 | Arch::Mips64, RelocKind::MipsHiLo) => {
                    list.push(one(5, 0)); // R_MIPS_HI16
                    list.push(Rel { offset: at + 4, ..one(6, 0) }); // R_MIPS_LO16
                }
                (Arch::Mips64, RelocKind::Abs64) => list.push(one(18, r.addend)), // R_MIPS_64
                (Arch::Mips64, RelocKind::Abs32) => list.push(one(2, r.addend)),  // R_MIPS_32
                (Arch::Mips64, RelocKind::MipsAbs64) => {
                    for (d, ty) in [(0, 29), (4, 28), (12, 5), (20, 6)] {
                        // R_MIPS_HIGHEST, R_MIPS_HIGHER, R_MIPS_HI16, R_MIPS_LO16
                        list.push(Rel { offset: at + d, ..one(ty, 0) });
                    }
                }
                (Arch::Riscv32, RelocKind::Abs32) => list.push(one(1, r.addend)), // R_RISCV_32
                (Arch::Riscv32, RelocKind::RiscvCall) => list.push(one(19, 0)),   // R_RISCV_CALL_PLT
                (Arch::Riscv32, RelocKind::RiscvHiLo) => {
                    list.push(one(26, 0)); // R_RISCV_HI20
                    list.push(Rel { offset: at + 4, ..one(27, 0) }); // R_RISCV_LO12_I
                }
                _ => return Err(unsupported()),
            }
        }
    }

    let mut strtab = Strings::new(&[0]);
    let mut syms = Vec::new();
    let sym = |out: &mut Vec<u8>, name: u32, value: u64, size: u64, info: u8, shndx: u16| {
        if elf64 {
            out.u32(name);
            out.u8(info);
            out.u8(0);
            out.u16(shndx);
            out.u64(value);
            out.u64(size);
        } else {
            out.u32(name);
            out.u32(value as u32);
            out.u32(size as u32);
            out.u8(info);
            out.u8(0);
            out.u16(shndx);
        }
    };
    sym(&mut syms, 0, 0, 0, 0, 0);
    for i in 0..nsec {
        sym(&mut syms, 0, 0, 0, STB_LOCAL << 4 | STT_SECTION, shndx(i));
    }
    for &i in &order {
        let s = &obj.symbols[i];
        let name = strtab.add(&s.name);
        let ty = if s.tls {
            STT_TLS
        } else if s.func {
            STT_FUNC
        } else if s.defined.is_some() {
            STT_OBJECT
        } else {
            STT_NOTYPE
        };
        let bind = match (s.linkage, s.defined.is_some()) {
            (Linkage::Local, true) => STB_LOCAL,
            (Linkage::Weak, true) => STB_WEAK,
            _ => STB_GLOBAL,
        };
        match s.defined {
            Some((sec, at, size)) => sym(&mut syms, name, at, size, bind << 4 | ty, shndx(sec)),
            None => sym(&mut syms, name, 0, 0, bind << 4 | ty, 0),
        }
    }

    let relbytes: Vec<Vec<u8>> = rels
        .iter()
        .map(|list| {
            let mut b = Vec::new();
            for r in list {
                match (elf64, rela) {
                    (true, _) if target.arch == Arch::Mips64 => {
                        // MIPS64's `r_info`: the symbol, then `r_ssym`, `r_type3`, `r_type2`, `r_type`.
                        b.u64(r.offset);
                        b.u32(r.symbol);
                        b.u8(0);
                        b.u8(0);
                        b.u8(0);
                        b.u8(r.ty as u8);
                        b.u64(r.addend as u64);
                    }
                    (true, _) => {
                        b.u64(r.offset);
                        b.u64(u64::from(r.symbol) << 32 | u64::from(r.ty));
                        b.u64(r.addend as u64);
                    }
                    (false, true) => {
                        b.u32(r.offset as u32);
                        b.u32(r.symbol << 8 | r.ty);
                        b.u32(r.addend as u32);
                    }
                    (false, false) => {
                        b.u32(r.offset as u32);
                        b.u32(r.symbol << 8 | r.ty);
                    }
                }
            }
            b
        })
        .collect();

    let ehsize = if elf64 { 64 } else { 52 };
    let mut out = Vec::new();
    out.resize(ehsize, 0);
    let mut placed = Vec::new();
    for (i, sec) in obj.sections.iter().enumerate() {
        out.align(sec.align.clamp(1, 64) as usize);
        placed.push(out.len());
        out.extend_from_slice(&contents[i]);
    }
    let mut rel_at = Vec::new();
    for b in &relbytes {
        out.align(8);
        rel_at.push(out.len());
        out.extend_from_slice(b);
    }
    out.align(8);
    let sym_at = out.len();
    out.extend_from_slice(&syms);
    let str_at = out.len();
    out.extend_from_slice(&strtab.bytes);

    let mut shstrtab = Strings::new(&[0]);
    let w = if elf64 { 8u64 } else { 4 };
    let relent = match (elf64, rela) {
        (true, _) => 24,
        (false, true) => 12,
        (false, false) => 8,
    };
    let syment = if elf64 { 24 } else { 16 };
    let mut headers: Vec<Header> = alloc::vec![(0, 0, 0, 0, 0, 0, 0, 0, 0)];
    let mut names = Vec::new();
    for (i, sec) in obj.sections.iter().enumerate() {
        let (name, ty, fl) = match sec.kind {
            Kind::Text => (".text", SHT_PROGBITS, SHF_ALLOC | SHF_EXECINSTR),
            Kind::Data => (".data", SHT_PROGBITS, SHF_ALLOC | SHF_WRITE),
            Kind::ReadOnly => (".rodata", SHT_PROGBITS, SHF_ALLOC),
            Kind::Bss => (".bss", SHT_NOBITS, SHF_ALLOC | SHF_WRITE),
            Kind::ThreadData => (".tdata", SHT_PROGBITS, SHF_ALLOC | SHF_WRITE | SHF_TLS),
            Kind::ThreadBss => (".tbss", SHT_NOBITS, SHF_ALLOC | SHF_WRITE | SHF_TLS),
            Kind::ThreadVars => return Err(Error("Mach-O's thread_vars in ELF".into())),
            Kind::InitArray => (".init_array", SHT_INIT_ARRAY, SHF_ALLOC | SHF_WRITE),
            Kind::FiniArray => (".fini_array", SHT_FINI_ARRAY, SHF_ALLOC | SHF_WRITE),
        };
        names.push(name);
        let entsize = if matches!(sec.kind, Kind::InitArray | Kind::FiniArray) { w } else { 0 };
        headers.push((shstrtab.add(name), ty, fl, placed[i], sec.size as usize, 0, 0, sec.align.max(1), entsize));
    }
    let symtab_index = (1 + 2 * nsec) as u32;
    for (i, b) in relbytes.iter().enumerate() {
        let name = format!("{}{}", if rela { ".rela" } else { ".rel" }, names[i]);
        headers.push((shstrtab.add(&name), if rela { SHT_RELA } else { SHT_REL }, SHF_INFO_LINK, rel_at[i], b.len(), symtab_index, (1 + i) as u32, w, relent));
    }
    headers.push((shstrtab.add(".symtab"), SHT_SYMTAB, 0, sym_at, syms.len(), symtab_index + 1, first_global, w, syment));
    headers.push((shstrtab.add(".strtab"), SHT_STRTAB, 0, str_at, strtab.bytes.len(), 0, 0, 1, 0));
    let shstrndx = headers.len();
    let shstr_name = shstrtab.add(".shstrtab");
    let note_name = shstrtab.add(".note.GNU-stack");
    let shstr_at = out.len();
    out.extend_from_slice(&shstrtab.bytes);
    headers.push((shstr_name, SHT_STRTAB, 0, shstr_at, shstrtab.bytes.len(), 0, 0, 1, 0));
    headers.push((note_name, SHT_PROGBITS, 0, shstr_at, 0, 0, 0, 1, 0));
    out.align(8);
    let sh_at = out.len();
    for &(name, ty, flags, offset, size, link, info, align, entsize) in &headers {
        if elf64 {
            out.u32(name);
            out.u32(ty);
            out.u64(flags);
            out.u64(0);
            out.u64(offset as u64);
            out.u64(size as u64);
            out.u32(link);
            out.u32(info);
            out.u64(align);
            out.u64(entsize);
        } else {
            out.u32(name);
            out.u32(ty);
            out.u32(flags as u32);
            out.u32(0);
            out.u32(offset as u32);
            out.u32(size as u32);
            out.u32(link);
            out.u32(info);
            out.u32(align as u32);
            out.u32(entsize as u32);
        }
    }

    let mut head = Vec::new();
    head.extend_from_slice(&[0x7f, b'E', b'L', b'F', if elf64 { 2 } else { 1 }, 1, 1, 0]);
    head.extend_from_slice(&[0; 8]);
    head.u16(1); // ET_REL
    head.u16(machine);
    head.u32(1);
    if elf64 {
        head.u64(0);
        head.u64(0);
        head.u64(sh_at as u64);
    } else {
        head.u32(0);
        head.u32(0);
        head.u32(sh_at as u32);
    }
    head.u32(flags);
    head.u16(ehsize as u16);
    head.u16(0);
    head.u16(0);
    head.u16(if elf64 { 64 } else { 40 });
    head.u16(headers.len() as u16);
    head.u16(shstrndx as u16);
    out[..ehsize].copy_from_slice(&head);
    Ok(out)
}

/// The AArch64 `ldr xt, [xn, #imm]` at `at` made `add xt, xn, #imm` (the symbol's own address,
/// not the GOT entry's contents).
pub(super) fn ldr_to_add(code: &mut [u8], at: usize) {
    let w = u32::from_le_bytes([code[at], code[at + 1], code[at + 2], code[at + 3]]);
    let add = 0x9100_0000 | (w & 0x003f_fc00) | (w & 0x3ff);
    code[at..at + 4].copy_from_slice(&add.to_le_bytes());
}
