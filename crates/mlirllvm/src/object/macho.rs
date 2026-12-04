//! Mach-O relocatable objects (`MH_OBJECT`, LLVM's `MachObjectWriter`) for arm64 and x86-64 macOS:
//! one segment of `__TEXT,__text`, `__DATA,__data`, `__TEXT,__const`, `__DATA,__bss`,
//! `__DATA,__mod_init_func` (those that have anything), `LC_BUILD_VERSION` (macOS 14.0), the
//! symbol table (locals, defined globals, undefined ones) and its `LC_DYSYMTAB` ranges. Symbols get
//! the C prefix `_`; addends are in place.
//!
//! A symbol's address in code is direct where the object defines the symbol and through the GOT
//! where it does not (`AdrpLdr`, `GotPcRel`).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::ir::Error;
use crate::codegen::{Linkage, RelocKind};

use super::{Arch, Kind, Obj, Put, Strings, Target};

const MH_MAGIC_64: u32 = 0xfeed_facf;
const MH_OBJECT: u32 = 1;
const MH_SUBSECTIONS_VIA_SYMBOLS: u32 = 0x2000;
const CPU_TYPE_X86_64: u32 = 0x0100_0007;
const CPU_TYPE_ARM64: u32 = 0x0100_000c;
const LC_SEGMENT_64: u32 = 0x19;
const LC_SYMTAB: u32 = 0x2;
const LC_DYSYMTAB: u32 = 0xb;
const LC_BUILD_VERSION: u32 = 0x32;
const PLATFORM_MACOS: u32 = 1;
const MACOS_14: u32 = 14 << 16;
const S_ZEROFILL: u32 = 0x1;
const S_MOD_INIT_FUNC_POINTERS: u32 = 0x9;
const S_MOD_TERM_FUNC_POINTERS: u32 = 0xa;
const S_THREAD_LOCAL_REGULAR: u32 = 0x11;
const S_THREAD_LOCAL_ZEROFILL: u32 = 0x12;
const S_THREAD_LOCAL_VARIABLES: u32 = 0x13;
const S_ATTR_PURE_INSTRUCTIONS: u32 = 0x8000_0000;
const S_ATTR_SOME_INSTRUCTIONS: u32 = 0x400;
const N_EXT: u8 = 0x1;
const N_SECT: u8 = 0xe;
const N_WEAK_DEF: u16 = 0x80;

pub(super) fn write(target: Target, obj: &Obj) -> Result<Vec<u8>, Error> {
    let (cputype, subtype) = match target.arch {
        Arch::X86_64 => (CPU_TYPE_X86_64, 3),
        Arch::AArch64 => (CPU_TYPE_ARM64, 0),
        arch => return Err(Error(format!("no Mach-O for {arch:?}"))),
    };
    let nsec = obj.sections.len();

    // Section addresses in the one segment.
    let mut addr = Vec::new();
    let mut vm = 0u64;
    for s in &obj.sections {
        vm = vm.next_multiple_of(s.align.max(1));
        addr.push(vm);
        vm += s.size;
    }

    // The symbol table: locals, defined globals by name, undefined ones by name (`LC_DYSYMTAB`).
    let class = |i: usize| {
        let s = &obj.symbols[i];
        match (s.defined.is_some(), s.linkage) {
            (true, Linkage::Local) => 0,
            (true, _) => 1,
            (false, _) => 2,
        }
    };
    let mut order: Vec<usize> = (0..obj.symbols.len()).collect();
    order.sort_by(|&a, &b| (class(a), &obj.symbols[a].name).cmp(&(class(b), &obj.symbols[b].name)));
    let mut index = alloc::vec![0u32; obj.symbols.len()];
    for (k, &i) in order.iter().enumerate() {
        index[i] = k as u32;
    }
    let nlocal = order.iter().filter(|&&i| class(i) == 0).count() as u32;
    let nextdef = order.iter().filter(|&&i| class(i) == 1).count() as u32;
    let nsyms = obj.symbols.len() as u32;

    let mut contents: Vec<Vec<u8>> = obj.sections.iter().map(|s| s.bytes.clone()).collect();
    let mut relocs: Vec<Vec<u8>> = Vec::new();
    for (si, sec) in obj.sections.iter().enumerate() {
        let code = &mut contents[si];
        let mut out = Vec::new();
        for r in sec.relocs.iter().rev() {
            let defined = obj.defined(r.symbol);
            let mut put = |offset: u64, pcrel: u32, length: u32, ty: u32| {
                out.u32(offset as u32);
                out.u32(index[r.symbol] | pcrel << 24 | length << 25 | 1 << 27 | ty << 28);
            };
            match (target.arch, r.kind) {
                (Arch::AArch64, RelocKind::Branch26) => put(r.offset, 1, 2, 2), // ARM64_RELOC_BRANCH26
                (Arch::AArch64 | Arch::X86_64, RelocKind::Abs64) => {
                    // ARM64_RELOC_UNSIGNED / X86_64_RELOC_UNSIGNED, the addend in place
                    code[r.offset as usize..r.offset as usize + 8].copy_from_slice(&r.addend.to_le_bytes());
                    put(r.offset, 0, 3, 0);
                }
                (Arch::AArch64, RelocKind::AdrpLdr) if defined => {
                    super::elf::ldr_to_add(code, r.offset as usize + 4);
                    put(r.offset + 4, 0, 2, 4); // ARM64_RELOC_PAGEOFF12
                    put(r.offset, 1, 2, 3); // ARM64_RELOC_PAGE21
                }
                (Arch::AArch64, RelocKind::AdrpLdr) => {
                    put(r.offset + 4, 0, 2, 6); // ARM64_RELOC_GOT_LOAD_PAGEOFF12
                    put(r.offset, 1, 2, 5); // ARM64_RELOC_GOT_LOAD_PAGE21
                }
                (Arch::AArch64, RelocKind::Tls) => {
                    put(r.offset + 4, 0, 2, 9); // ARM64_RELOC_TLVP_LOAD_PAGEOFF12
                    put(r.offset, 1, 2, 8); // ARM64_RELOC_TLVP_LOAD_PAGE21
                }
                (Arch::X86_64, RelocKind::Tls) => put(r.offset, 1, 2, 9), // X86_64_RELOC_TLV
                (Arch::X86_64, RelocKind::Rel32) => put(r.offset, 1, 2, 2), // X86_64_RELOC_BRANCH
                (Arch::X86_64, RelocKind::GotPcRel) if defined => {
                    code[r.offset as usize - 2] = 0x8d; // `mov` made `lea`
                    put(r.offset, 1, 2, 1); // X86_64_RELOC_SIGNED
                }
                (Arch::X86_64, RelocKind::GotPcRel) => put(r.offset, 1, 2, 3), // X86_64_RELOC_GOT_LOAD
                (arch, kind) => return Err(Error(format!("a {kind:?} relocation in Mach-O for {arch:?}"))),
            }
        }
        relocs.push(out);
    }

    let mut strings = Strings::new(&[b' ', 0]);
    let mut symtab = Vec::new();
    for &i in &order {
        let s = &obj.symbols[i];
        let mut name = String::from(if s.verbatim { "" } else { "_" });
        name.push_str(&s.name);
        symtab.u32(strings.add(&name));
        match s.defined {
            Some((sec, at, _)) => {
                symtab.u8(N_SECT | if s.linkage == Linkage::Local { 0 } else { N_EXT });
                symtab.u8((sec + 1) as u8);
                symtab.u16(if s.linkage == Linkage::Weak { N_WEAK_DEF } else { 0 });
                symtab.u64(addr[sec] + at);
            }
            None => {
                symtab.u8(N_EXT);
                symtab.u8(0);
                symtab.u16(0);
                symtab.u64(0);
            }
        }
    }
    strings.bytes.align(8);

    let segment_size: usize = 72 + 80 * nsec;
    let sizeofcmds = segment_size + 24 + 24 + 80;
    let header: usize = 32;
    let mut at = header + sizeofcmds;
    let mut file_at = Vec::new();
    for (i, s) in obj.sections.iter().enumerate() {
        if s.kind.zerofill() {
            file_at.push(0);
            continue;
        }
        at = at.next_multiple_of(s.align.clamp(1, 4096) as usize);
        file_at.push(at);
        at += contents[i].len();
    }
    let mut reloc_at = Vec::new();
    for r in &relocs {
        at = at.next_multiple_of(8);
        reloc_at.push(at);
        at += r.len();
    }
    let sym_at = at.next_multiple_of(8);
    let str_at = sym_at + symtab.len();
    let seg_file_start = file_at.iter().zip(&obj.sections).find(|(_, s)| !s.kind.zerofill()).map_or(header + sizeofcmds, |(a, _)| *a);
    let seg_file_end = file_at.iter().zip(&obj.sections).zip(&contents).filter(|((_, s), _)| !s.kind.zerofill()).map(|((a, _), c)| a + c.len()).max().unwrap_or(seg_file_start);

    let mut out = Vec::new();
    out.u32(MH_MAGIC_64);
    out.u32(cputype);
    out.u32(subtype);
    out.u32(MH_OBJECT);
    out.u32(4);
    out.u32(sizeofcmds as u32);
    out.u32(MH_SUBSECTIONS_VIA_SYMBOLS);
    out.u32(0);

    out.u32(LC_SEGMENT_64);
    out.u32(segment_size as u32);
    out.extend_from_slice(&[0; 16]);
    out.u64(0);
    out.u64(vm);
    out.u64(seg_file_start as u64);
    out.u64((seg_file_end - seg_file_start) as u64);
    out.u32(7);
    out.u32(7);
    out.u32(nsec as u32);
    out.u32(0);
    let name16 = |out: &mut Vec<u8>, s: &str| {
        let mut b = [0u8; 16];
        b[..s.len()].copy_from_slice(s.as_bytes());
        out.extend_from_slice(&b);
    };
    for (i, s) in obj.sections.iter().enumerate() {
        let (sect, seg, flags) = match s.kind {
            Kind::Text => ("__text", "__TEXT", S_ATTR_PURE_INSTRUCTIONS | S_ATTR_SOME_INSTRUCTIONS),
            Kind::Data => ("__data", "__DATA", 0),
            Kind::ReadOnly => ("__const", "__TEXT", 0),
            Kind::Bss => ("__bss", "__DATA", S_ZEROFILL),
            Kind::ThreadData => ("__thread_data", "__DATA", S_THREAD_LOCAL_REGULAR),
            Kind::ThreadBss => ("__thread_bss", "__DATA", S_THREAD_LOCAL_ZEROFILL),
            Kind::ThreadVars => ("__thread_vars", "__DATA", S_THREAD_LOCAL_VARIABLES),
            Kind::InitArray => ("__mod_init_func", "__DATA", S_MOD_INIT_FUNC_POINTERS),
            Kind::FiniArray => ("__mod_term_func", "__DATA", S_MOD_TERM_FUNC_POINTERS),
        };
        name16(&mut out, sect);
        name16(&mut out, seg);
        out.u64(addr[i]);
        out.u64(s.size);
        out.u32(file_at[i] as u32);
        out.u32(s.align.max(1).trailing_zeros());
        out.u32(if relocs[i].is_empty() { 0 } else { reloc_at[i] as u32 });
        out.u32((relocs[i].len() / 8) as u32);
        out.u32(flags);
        out.u32(0);
        out.u32(0);
        out.u32(0);
    }

    out.u32(LC_BUILD_VERSION);
    out.u32(24);
    out.u32(PLATFORM_MACOS);
    out.u32(MACOS_14);
    out.u32(0);
    out.u32(0);

    out.u32(LC_SYMTAB);
    out.u32(24);
    out.u32(sym_at as u32);
    out.u32(nsyms);
    out.u32(str_at as u32);
    out.u32(strings.bytes.len() as u32);

    out.u32(LC_DYSYMTAB);
    out.u32(80);
    for v in [0, nlocal, nlocal, nextdef, nlocal + nextdef, nsyms - nlocal - nextdef] {
        out.u32(v);
    }
    out.extend_from_slice(&[0; 48]);

    for (i, s) in obj.sections.iter().enumerate() {
        if s.kind.zerofill() {
            continue;
        }
        out.resize(file_at[i], 0);
        out.extend_from_slice(&contents[i]);
    }
    for (i, r) in relocs.iter().enumerate() {
        out.resize(reloc_at[i], 0);
        out.extend_from_slice(r);
    }
    out.resize(sym_at, 0);
    out.extend_from_slice(&symtab);
    out.extend_from_slice(&strings.bytes);
    Ok(out)
}
