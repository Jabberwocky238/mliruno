//! Mach-O relocatable objects (`MH_OBJECT`, LLVM's `MachObjectWriter`) for arm64 and x86-64 macOS:
//! one `__TEXT,__text` section, `LC_BUILD_VERSION` (macOS 14.0), the symbol table and its
//! `LC_DYSYMTAB` ranges. Symbols get the C prefix `_`; addends are in place (zero here).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::Error;
use mlirllvm::RelocKind;

use super::{Arch, Put, Strings, Target, Text};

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
const S_ATTR_PURE_INSTRUCTIONS: u32 = 0x8000_0000;
const S_ATTR_SOME_INSTRUCTIONS: u32 = 0x400;
const N_EXT: u8 = 0x1;
const N_SECT: u8 = 0xe;

pub(super) fn write(target: Target, text: &Text) -> Result<Vec<u8>, Error> {
    let (cputype, subtype) = match target.arch {
        Arch::X86_64 => (CPU_TYPE_X86_64, 3),
        Arch::AArch64 => (CPU_TYPE_ARM64, 0),
        arch => return Err(Error(format!("no Mach-O for {arch:?}"))),
    };

    // The symbol table: defined globals by name, then undefined ones by name (`LC_DYSYMTAB`).
    let mut order: Vec<usize> = (0..text.symbols.len()).collect();
    order.sort_by(|&a, &b| {
        let (sa, sb) = (&text.symbols[a], &text.symbols[b]);
        (sa.defined.is_none(), &sa.name).cmp(&(sb.defined.is_none(), &sb.name))
    });
    let mut index = Vec::new();
    index.resize(text.symbols.len(), 0u32);
    for (k, &i) in order.iter().enumerate() {
        index[i] = k as u32;
    }
    let ndefined = text.symbols.iter().filter(|s| s.defined.is_some()).count() as u32;
    let nsyms = text.symbols.len() as u32;

    let mut relocs = Vec::new();
    for r in text.relocs.iter().rev() {
        // (pcrel, log2 length, type)
        let (pcrel, length, ty) = match (target.arch, r.kind) {
            (Arch::AArch64, RelocKind::Branch26) => (1, 2, 2), // ARM64_RELOC_BRANCH26
            (Arch::AArch64, RelocKind::Abs64) => (0, 3, 0),    // ARM64_RELOC_UNSIGNED
            (Arch::X86_64, RelocKind::Rel32) => (1, 2, 2),     // X86_64_RELOC_BRANCH
            (Arch::X86_64, RelocKind::Abs64) => (0, 3, 0),     // X86_64_RELOC_UNSIGNED
            (arch, kind) => return Err(Error(format!("a {kind:?} relocation in Mach-O for {arch:?}"))),
        };
        relocs.u32(r.offset as u32);
        relocs.u32(index[r.symbol] | pcrel << 24 | length << 25 | 1 << 27 | ty << 28);
    }

    let mut strings = Strings::new(&[b' ', 0]);
    let mut symtab = Vec::new();
    for &i in &order {
        let s = &text.symbols[i];
        let mut name = String::from("_");
        name.push_str(&s.name);
        symtab.u32(strings.add(&name));
        match s.defined {
            Some((at, _)) => {
                symtab.u8(N_SECT | N_EXT);
                symtab.u8(1);
                symtab.u16(0);
                symtab.u64(at);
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

    let segment_size: usize = 72 + 80;
    let sizeofcmds = segment_size + 24 + 24 + 80;
    let header: usize = 32;
    let text_at = (header + sizeofcmds).next_multiple_of(16);
    let reloc_at = (text_at + text.bytes.len()).next_multiple_of(8);
    let sym_at = reloc_at + relocs.len();
    let str_at = sym_at + symtab.len();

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
    out.u64(text.bytes.len() as u64);
    out.u64(text_at as u64);
    out.u64(text.bytes.len() as u64);
    out.u32(7);
    out.u32(7);
    out.u32(1);
    out.u32(0);
    let name16 = |out: &mut Vec<u8>, s: &str| {
        let mut b = [0u8; 16];
        b[..s.len()].copy_from_slice(s.as_bytes());
        out.extend_from_slice(&b);
    };
    name16(&mut out, "__text");
    name16(&mut out, "__TEXT");
    out.u64(0);
    out.u64(text.bytes.len() as u64);
    out.u32(text_at as u32);
    out.u32(4); // 2^4
    out.u32(if text.relocs.is_empty() { 0 } else { reloc_at as u32 });
    out.u32(text.relocs.len() as u32);
    out.u32(S_ATTR_PURE_INSTRUCTIONS | S_ATTR_SOME_INSTRUCTIONS);
    out.u32(0);
    out.u32(0);
    out.u32(0);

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
    for v in [0, 0, 0, ndefined, ndefined, nsyms - ndefined] {
        out.u32(v);
    }
    out.extend_from_slice(&[0; 48]);

    out.resize(text_at, 0);
    out.extend_from_slice(&text.bytes);
    out.resize(reloc_at, 0);
    out.extend_from_slice(&relocs);
    out.extend_from_slice(&symtab);
    out.extend_from_slice(&strings.bytes);
    Ok(out)
}
