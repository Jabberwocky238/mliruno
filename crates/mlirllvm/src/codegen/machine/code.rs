//! What every backend gives for a function: its bytes and where symbols' addresses go in them
//! (LLVM's `MCFixup`s, in no object file's terms: `mlirtarget::object` writes them as ELF, Mach-O
//! or COFF relocations), and how far a call may reach (`CodeModel`).

use alloc::string::String;
use alloc::vec::Vec;

/// A function's machine code: its symbol, bytes and the places a symbol's address goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineCode {
    pub name: String,
    pub bytes: Vec<u8>,
    pub relocs: Vec<MachineReloc>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineReloc {
    pub offset: usize,
    pub symbol: String,
    pub kind: RelocKind,
}

/// How the address of a callee is written at a relocation's offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelocKind {
    /// Eight bytes, the absolute address (a literal the code loads: `ldr x16, #8` / `movabs`).
    Abs64,
    /// Four bytes, the absolute address (`R_386_32`: `mov eax, imm32`).
    Abs32,
    /// An AArch64 `bl`'s 26-bit word offset (`R_AARCH64_CALL26`, `ARM64_RELOC_BRANCH26`).
    Branch26,
    /// Four bytes, the distance from their end (`call rel32`: `R_X86_64_PLT32`, `R_386_PC32`,
    /// `X86_64_RELOC_BRANCH`).
    Rel32,
    /// `lui` / `addiu` (`R_MIPS_HI16`, `R_MIPS_LO16`): the address's halves, the low one signed.
    MipsHiLo,
    /// `lui` / `daddiu` / `dsll` / `daddiu` / `dsll` / `daddiu` (`R_MIPS_HIGHEST`, `R_MIPS_HIGHER`,
    /// `R_MIPS_HI16`, `R_MIPS_LO16`).
    MipsAbs64,
    /// `auipc` / `jalr` (`R_RISCV_CALL_PLT`): the distance from the `auipc`.
    RiscvCall,
}

/// How far from its callers a callee may be (LLVM's `CodeModel`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeModel {
    /// Anywhere: a call loads the callee's absolute address (`Abs64`), as a JIT that places code
    /// away from what it calls needs.
    #[default]
    Large,
    /// Within ±128 MiB (AArch64) / ±2 GiB (x86-64): a PC-relative call (`Branch26` / `Rel32`), as
    /// an object file for a linker has.
    Small,
}

impl MachineReloc {
    /// Writes `address` (the callee's) into `code` as `kind` says, the code placed at `base`.
    pub fn apply(&self, code: &mut [u8], base: u64, address: u64, big_endian: bool) {
        let at = self.offset;
        let word = |code: &[u8], i: usize| {
            let b = [code[i], code[i + 1], code[i + 2], code[i + 3]];
            if big_endian { u32::from_be_bytes(b) } else { u32::from_le_bytes(b) }
        };
        let put = |code: &mut [u8], i: usize, w: u32| code[i..i + 4].copy_from_slice(&if big_endian { w.to_be_bytes() } else { w.to_le_bytes() });
        // The 16-bit pieces as `lui` / `addiu` add them: each one with the carries of the signed ones below.
        let half = |v: u64, shift: u32| {
            let carry: u64 = (16..=shift).step_by(16).map(|k| 1u64 << (k - 1)).sum();
            ((v.wrapping_add(carry) >> shift) & 0xffff) as u32
        };
        match self.kind {
            RelocKind::Abs64 => code[at..at + 8].copy_from_slice(&address.to_le_bytes()),
            RelocKind::Abs32 => code[at..at + 4].copy_from_slice(&(address as u32).to_le_bytes()),
            RelocKind::Branch26 => {
                let rel = address.wrapping_sub(base + at as u64) as i64 >> 2;
                let w = word(code, at);
                put(code, at, (w & 0xfc00_0000) | (rel as u32 & 0x03ff_ffff));
            }
            RelocKind::Rel32 => {
                let rel = address.wrapping_sub(base + at as u64 + 4) as u32;
                put(code, at, rel);
            }
            RelocKind::MipsHiLo => {
                for (i, shift) in [(0, 16), (4, 0)] {
                    let w = word(code, at + i);
                    put(code, at + i, (w & 0xffff_0000) | half(address, shift));
                }
            }
            RelocKind::MipsAbs64 => {
                for (i, shift) in [(0, 48), (4, 32), (12, 16), (20, 0)] {
                    let w = word(code, at + i);
                    put(code, at + i, (w & 0xffff_0000) | half(address, shift));
                }
            }
            RelocKind::RiscvCall => {
                let rel = address.wrapping_sub(base + at as u64);
                let hi = (rel.wrapping_add(0x800) >> 12) as u32 & 0xfffff;
                let lo = (rel as u32) & 0xfff;
                let auipc = word(code, at);
                put(code, at, (auipc & 0xfff) | hi << 12);
                let jalr = word(code, at + 4);
                put(code, at + 4, (jalr & 0x000f_ffff) | lo << 20);
            }
        }
    }
}
