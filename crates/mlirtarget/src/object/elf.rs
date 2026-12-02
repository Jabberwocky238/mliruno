//! ELF relocatable objects (`ET_REL`, LLVM's `ELFObjectWriter`): ELF32 for i686, MIPS o32 and
//! RV32, ELF64 for x86-64, AArch64 and MIPS n64; REL where the psABI has implicit addends (i386,
//! o32), RELA elsewhere. Sections: `.text`, its relocations, `.symtab`, `.strtab`, `.shstrtab` and
//! an empty `.note.GNU-stack` (no executable stack).

use alloc::format;
use alloc::vec::Vec;

use mlirformat::Error;
use mlirllvm::RelocKind;

use super::{Arch, Put, Strings, Target, Text};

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
const SHT_REL: u32 = 9;
const SHF_ALLOC: u64 = 0x2;
const SHF_EXECINSTR: u64 = 0x4;
const SHF_INFO_LINK: u64 = 0x40;

const STB_LOCAL: u8 = 0;
const STB_GLOBAL: u8 = 1;
const STT_NOTYPE: u8 = 0;
const STT_FUNC: u8 = 2;
const STT_SECTION: u8 = 3;

/// One relocation record: where, its type, its addend.
struct Rel {
    offset: u64,
    symbol: u32,
    ty: u32,
    addend: i64,
}

pub(super) fn write(target: Target, text: &Text) -> Result<Vec<u8>, Error> {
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

    // Symbols: the null one, `.text`'s section symbol, then the globals in `text.symbols`' order.
    let first_global = 2u32;
    let index = |i: usize| first_global + i as u32;
    let mut code = text.bytes.clone();
    let mut rels = Vec::new();
    for r in &text.relocs {
        let at = r.offset;
        let sym = index(r.symbol);
        let one = |ty: u32, addend: i64| Rel { offset: at, symbol: sym, ty, addend };
        let unsupported = || Error(format!("a {:?} relocation in ELF for {:?}", r.kind, target.arch));
        match (target.arch, r.kind) {
            (Arch::X86_64, RelocKind::Abs64) => rels.push(one(1, 0)),       // R_X86_64_64
            (Arch::X86_64, RelocKind::Abs32) => rels.push(one(10, 0)),      // R_X86_64_32
            (Arch::X86_64, RelocKind::Rel32) => rels.push(one(4, -4)),      // R_X86_64_PLT32
            (Arch::AArch64, RelocKind::Abs64) => rels.push(one(257, 0)),    // R_AARCH64_ABS64
            (Arch::AArch64, RelocKind::Branch26) => rels.push(one(283, 0)), // R_AARCH64_CALL26
            (Arch::X86, RelocKind::Abs32) => rels.push(one(1, 0)),          // R_386_32
            (Arch::X86, RelocKind::Rel32) => {
                // R_386_PC32, its addend (from the field's end) in place.
                code[at as usize..at as usize + 4].copy_from_slice(&(-4i32).to_le_bytes());
                rels.push(one(2, 0));
            }
            (Arch::Mips32, RelocKind::Abs32) => rels.push(one(2, 0)), // R_MIPS_32
            (Arch::Mips32 | Arch::Mips64, RelocKind::MipsHiLo) => {
                rels.push(one(5, 0)); // R_MIPS_HI16
                rels.push(Rel { offset: at + 4, ..one(6, 0) }); // R_MIPS_LO16
            }
            (Arch::Mips64, RelocKind::Abs64) => rels.push(one(18, 0)), // R_MIPS_64
            (Arch::Mips64, RelocKind::MipsAbs64) => {
                for (d, ty) in [(0, 29), (4, 28), (12, 5), (20, 6)] {
                    // R_MIPS_HIGHEST, R_MIPS_HIGHER, R_MIPS_HI16, R_MIPS_LO16
                    rels.push(Rel { offset: at + d, ..one(ty, 0) });
                }
            }
            (Arch::Riscv32, RelocKind::Abs32) => rels.push(one(1, 0)),      // R_RISCV_32
            (Arch::Riscv32, RelocKind::RiscvCall) => rels.push(one(19, 0)), // R_RISCV_CALL_PLT
            _ => return Err(unsupported()),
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
    sym(&mut syms, 0, 0, 0, STB_LOCAL << 4 | STT_SECTION, 1);
    for s in &text.symbols {
        let name = strtab.add(&s.name);
        match s.defined {
            Some((at, size)) => sym(&mut syms, name, at, size, STB_GLOBAL << 4 | STT_FUNC, 1),
            None => sym(&mut syms, name, 0, 0, STB_GLOBAL << 4 | STT_NOTYPE, 0),
        }
    }

    let mut relbytes = Vec::new();
    for r in &rels {
        match (elf64, rela) {
            (true, _) if target.arch == Arch::Mips64 => {
                // MIPS64's `r_info`: the symbol, then `r_ssym`, `r_type3`, `r_type2`, `r_type`.
                relbytes.u64(r.offset);
                relbytes.u32(r.symbol);
                relbytes.u8(0);
                relbytes.u8(0);
                relbytes.u8(0);
                relbytes.u8(r.ty as u8);
                relbytes.u64(r.addend as u64);
            }
            (true, _) => {
                relbytes.u64(r.offset);
                relbytes.u64(u64::from(r.symbol) << 32 | u64::from(r.ty));
                relbytes.u64(r.addend as u64);
            }
            (false, true) => {
                relbytes.u32(r.offset as u32);
                relbytes.u32(r.symbol << 8 | r.ty);
                relbytes.u32(r.addend as u32);
            }
            (false, false) => {
                relbytes.u32(r.offset as u32);
                relbytes.u32(r.symbol << 8 | r.ty);
            }
        }
    }

    let mut shstrtab = Strings::new(&[0]);
    let names = [
        shstrtab.add(".text"),
        shstrtab.add(if rela { ".rela.text" } else { ".rel.text" }),
        shstrtab.add(".symtab"),
        shstrtab.add(".strtab"),
        shstrtab.add(".shstrtab"),
        shstrtab.add(".note.GNU-stack"),
    ];

    let ehsize = if elf64 { 64 } else { 52 };
    let mut out = Vec::new();
    out.resize(ehsize, 0);
    out.align(16);
    let text_at = out.len();
    out.extend_from_slice(&code);
    out.align(8);
    let rel_at = out.len();
    out.extend_from_slice(&relbytes);
    out.align(8);
    let sym_at = out.len();
    out.extend_from_slice(&syms);
    let str_at = out.len();
    out.extend_from_slice(&strtab.bytes);
    let shstr_at = out.len();
    out.extend_from_slice(&shstrtab.bytes);
    out.align(8);
    let sh_at = out.len();

    let w = if elf64 { 8u64 } else { 4 };
    let relent = match (elf64, rela) {
        (true, _) => 24,
        (false, true) => 12,
        (false, false) => 8,
    };
    let syment = if elf64 { 24 } else { 16 };
    // (name, type, flags, offset, size, link, info, align, entsize)
    let sections: [(u32, u32, u64, usize, usize, u32, u32, u64, u64); 7] = [
        (0, 0, 0, 0, 0, 0, 0, 0, 0),
        (names[0], SHT_PROGBITS, SHF_ALLOC | SHF_EXECINSTR, text_at, code.len(), 0, 0, 16, 0),
        (names[1], if rela { SHT_RELA } else { SHT_REL }, SHF_INFO_LINK, rel_at, relbytes.len(), 3, 1, w, relent),
        (names[2], SHT_SYMTAB, 0, sym_at, syms.len(), 4, first_global, w, syment),
        (names[3], SHT_STRTAB, 0, str_at, strtab.bytes.len(), 0, 0, 1, 0),
        (names[4], SHT_STRTAB, 0, shstr_at, shstrtab.bytes.len(), 0, 0, 1, 0),
        (names[5], SHT_PROGBITS, 0, shstr_at, 0, 0, 0, 1, 0),
    ];
    for (name, ty, flags, offset, size, link, info, align, entsize) in sections {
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
    head.u16(sections.len() as u16);
    head.u16(5);
    out[..ehsize].copy_from_slice(&head);
    Ok(out)
}
