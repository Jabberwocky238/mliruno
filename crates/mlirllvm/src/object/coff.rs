//! COFF objects (LLVM's `WinCOFFObjectWriter`) for x86-64 and arm64 Windows: one `.text` section,
//! its relocations, the symbol table (the section's symbol with its auxiliary record, then the
//! functions and what they call) and the string table of names past 8 bytes.

use alloc::format;
use alloc::vec::Vec;

use crate::ir::Error;
use crate::codegen::RelocKind;

use super::{Arch, Obj, Put, Strings, Target};

const IMAGE_FILE_MACHINE_AMD64: u16 = 0x8664;
const IMAGE_FILE_MACHINE_ARM64: u16 = 0xaa64;
/// `CNT_CODE | ALIGN_16BYTES | MEM_EXECUTE | MEM_READ`.
const TEXT_CHARACTERISTICS: u32 = 0x0000_0020 | 0x0050_0000 | 0x2000_0000 | 0x4000_0000;
const IMAGE_SYM_CLASS_EXTERNAL: u8 = 2;
const IMAGE_SYM_CLASS_STATIC: u8 = 3;
const IMAGE_SYM_DTYPE_FUNCTION: u16 = 0x20;

pub(super) fn write(target: Target, obj: &Obj) -> Result<Vec<u8>, Error> {
    if obj.sections.len() > 1 {
        return Err(Error("no data sections in COFF yet".into()));
    }
    let text = &obj.sections[0];
    let machine = match target.arch {
        Arch::X86_64 => IMAGE_FILE_MACHINE_AMD64,
        Arch::AArch64 => IMAGE_FILE_MACHINE_ARM64,
        arch => return Err(Error(format!("no COFF for {arch:?}"))),
    };
    // The section symbol and its auxiliary record come first.
    let first = 2u32;
    let mut relocs = Vec::new();
    for r in &text.relocs {
        let ty: u16 = match (target.arch, r.kind) {
            (Arch::X86_64, RelocKind::Abs64) => 1,   // IMAGE_REL_AMD64_ADDR64
            (Arch::X86_64, RelocKind::Abs32) => 2,   // IMAGE_REL_AMD64_ADDR32
            (Arch::X86_64, RelocKind::Rel32) => 4,   // IMAGE_REL_AMD64_REL32
            (Arch::AArch64, RelocKind::Abs64) => 0xe, // IMAGE_REL_ARM64_ADDR64
            (Arch::AArch64, RelocKind::Branch26) => 3, // IMAGE_REL_ARM64_BRANCH26
            (arch, kind) => return Err(Error(format!("a {kind:?} relocation in COFF for {arch:?}"))),
        };
        relocs.u32(r.offset as u32);
        relocs.u32(first + r.symbol as u32);
        relocs.u16(ty);
    }

    let mut strings = Strings::new(&[0; 4]);
    let mut symtab = Vec::new();
    let name8 = |out: &mut Vec<u8>, strings: &mut Strings, s: &str| {
        if s.len() <= 8 {
            let mut b = [0u8; 8];
            b[..s.len()].copy_from_slice(s.as_bytes());
            out.extend_from_slice(&b);
        } else {
            out.u32(0);
            out.u32(strings.add(s));
        }
    };
    name8(&mut symtab, &mut strings, ".text");
    symtab.u32(0);
    symtab.u16(1);
    symtab.u16(0);
    symtab.u8(IMAGE_SYM_CLASS_STATIC);
    symtab.u8(1);
    // The section definition: its length, relocation count, line numbers, checksum, number, selection.
    symtab.u32(text.bytes.len() as u32);
    symtab.u16(text.relocs.len() as u16);
    symtab.u16(0);
    symtab.u32(0);
    symtab.u16(0);
    symtab.u8(0);
    symtab.extend_from_slice(&[0; 3]);
    for s in &obj.symbols {
        name8(&mut symtab, &mut strings, &s.name);
        match s.defined {
            Some((_, at, _)) => {
                symtab.u32(at as u32);
                symtab.u16(1);
            }
            None => {
                symtab.u32(0);
                symtab.u16(0);
            }
        }
        symtab.u16(IMAGE_SYM_DTYPE_FUNCTION);
        symtab.u8(IMAGE_SYM_CLASS_EXTERNAL);
        symtab.u8(0);
    }
    let size = strings.bytes.len() as u32;
    strings.bytes[..4].copy_from_slice(&size.to_le_bytes());

    let header: usize = 20 + 40;
    let text_at = header.next_multiple_of(16);
    let reloc_at = text_at + text.bytes.len();
    let sym_at = reloc_at + relocs.len();
    let nsyms = first + obj.symbols.len() as u32;

    let mut out = Vec::new();
    out.u16(machine);
    out.u16(1);
    out.u32(0);
    out.u32(sym_at as u32);
    out.u32(nsyms);
    out.u16(0);
    out.u16(0);

    out.extend_from_slice(b".text\0\0\0");
    out.u32(0);
    out.u32(0);
    out.u32(text.bytes.len() as u32);
    out.u32(text_at as u32);
    out.u32(if text.relocs.is_empty() { 0 } else { reloc_at as u32 });
    out.u32(0);
    out.u16(text.relocs.len() as u16);
    out.u16(0);
    out.u32(TEXT_CHARACTERISTICS);

    out.resize(text_at, 0);
    out.extend_from_slice(&text.bytes);
    out.extend_from_slice(&relocs);
    out.extend_from_slice(&symtab);
    out.extend_from_slice(&strings.bytes);
    Ok(out)
}
