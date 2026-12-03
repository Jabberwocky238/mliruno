//! Relocatable object files from mlirllvm's machine code (LLVM's `MCObjectWriter`s): ELF for
//! every CPU target, Mach-O for arm64 / x86-64, COFF for x86-64 / arm64. One way: a linker reads
//! them, nothing here reads them back.
//!
//! A module's functions go into one text section, each 16-byte aligned and global; the symbols
//! their relocations name and nothing defines are undefined. Each `RelocKind` becomes the
//! format's relocation(s) for it (`MipsHiLo` the `HI16` / `LO16` pair, and so on), the bytes it
//! covers cleared, so that a format whose addends are in place (REL, Mach-O, COFF) reads zero.

mod coff;
mod elf;
mod macho;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlirformat::Error;
use mlirllvm::{MachineCode, RelocKind};
use mlirpass::{Body, Emit, OpId, OptLevel};

/// The instruction set an object file is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch {
    X86_64,
    AArch64,
    X86,
    /// MIPS32r2, o32, little-endian.
    Mips32,
    /// MIPS64r2, n64, little-endian.
    Mips64,
    /// RV32I, ilp32.
    Riscv32,
}

/// The object file format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Elf,
    MachO,
    Coff,
}

/// What a target triple says an object file is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub arch: Arch,
    pub format: Format,
}

impl Target {
    /// `arm64-apple-macosx14.0`, `x86_64-linux-gnu`, `mipsel-linux-gnu`, `x86_64-w64-windows-gnu`, ...
    pub fn parse(triple: &str) -> Result<Target, Error> {
        let mut parts = triple.split('-');
        let arch = match parts.next().unwrap_or("") {
            "x86_64" | "amd64" => Arch::X86_64,
            "aarch64" | "arm64" => Arch::AArch64,
            "i386" | "i486" | "i586" | "i686" | "x86" => Arch::X86,
            "mipsel" | "mipsisa32r2el" => Arch::Mips32,
            "mips64el" | "mipsisa64r2el" => Arch::Mips64,
            "riscv32" => Arch::Riscv32,
            other => return Err(Error(format!("no object files for the architecture {other:?} (of {triple:?})"))),
        };
        let rest: Vec<&str> = parts.collect();
        let has = |w: &str| rest.iter().any(|p| p.starts_with(w));
        let format = if has("apple") || has("darwin") || has("macos") || has("ios") {
            Format::MachO
        } else if has("windows") || has("win32") || has("mingw") {
            Format::Coff
        } else {
            Format::Elf
        };
        let ok = match format {
            Format::Elf => true,
            Format::MachO | Format::Coff => matches!(arch, Arch::X86_64 | Arch::AArch64),
        };
        if !ok {
            return Err(Error(format!("no {format:?} object files for {arch:?} (of {triple:?})")));
        }
        Ok(Target { arch, format })
    }

    fn word(self) -> usize {
        match self.arch {
            Arch::X86_64 | Arch::AArch64 | Arch::Mips64 => 8,
            Arch::X86 | Arch::Mips32 | Arch::Riscv32 => 4,
        }
    }
}

/// The machine code of every function in `root`, for `target` at `level`: calls PC-relative where
/// the target has them (`CodeModel::Small`); the functions are compiled on `x`.
pub fn compile<X: moremath::Executor + Sync>(body: &Body<'_>, root: OpId, target: Target, level: OptLevel, x: &X) -> Result<Vec<MachineCode>, Error> {
    #[allow(unused_variables)]
    let optimism = match level {
        OptLevel::O0 => mlirllvm::Optimism::O0,
        OptLevel::O1 => mlirllvm::Optimism::O1,
        OptLevel::O2 => mlirllvm::Optimism::O2,
        _ => mlirllvm::Optimism::O3,
    };
    let code_model = mlirllvm::CodeModel::Small;
    match target.arch {
        #[cfg(feature = "target.x86_64")]
        Arch::X86_64 => mlirllvm::X86_64Emit { level, code_model }.emit(body, root, x),
        #[cfg(feature = "target.aarch64")]
        Arch::AArch64 => mlirllvm::AArch64Emit { level, code_model }.emit(body, root, x),
        #[cfg(feature = "target.x86")]
        Arch::X86 => mlirllvm::X86Emit { optimism }.emit(body, root, x),
        #[cfg(feature = "target.mips32")]
        Arch::Mips32 => mlirllvm::Mips32Emit { optimism }.emit(body, root, x),
        #[cfg(feature = "target.mips64")]
        Arch::Mips64 => mlirllvm::Mips64Emit { optimism }.emit(body, root, x),
        #[cfg(feature = "target.riscv32")]
        Arch::Riscv32 => mlirllvm::Riscv32Emit { optimism }.emit(body, root, x),
        #[allow(unreachable_patterns)]
        arch => Err(Error(format!("the {arch:?} backend is not built in (its `target.*` feature)"))),
    }
}

/// An object file of `functions` for `target`.
pub fn write(target: Target, functions: &[MachineCode]) -> Result<Vec<u8>, Error> {
    let text = Text::of(target, functions)?;
    match target.format {
        Format::Elf => elf::write(target, &text),
        Format::MachO => macho::write(target, &text),
        Format::Coff => coff::write(target, &text),
    }
}

/// The text section the writers lay out: the functions' bytes, their symbols, the relocations.
struct Text {
    bytes: Vec<u8>,
    /// Defined symbols first (in order of address), then undefined ones (by name).
    symbols: Vec<Symbol>,
    relocs: Vec<Reloc>,
}

struct Symbol {
    name: String,
    /// Offset and size in the section; `None`: undefined.
    defined: Option<(u64, u64)>,
}

struct Reloc {
    offset: u64,
    symbol: usize,
    kind: RelocKind,
}

/// Each function's alignment in the section.
const ALIGN: usize = 16;

impl Text {
    fn of(target: Target, functions: &[MachineCode]) -> Result<Text, Error> {
        let mut bytes = Vec::new();
        let mut symbols: Vec<Symbol> = Vec::new();
        let mut placed = Vec::new();
        for f in functions {
            if symbols.iter().any(|s| s.name == f.name) {
                return Err(Error(format!("@{} is defined twice", f.name)));
            }
            pad(target, &mut bytes);
            let at = bytes.len();
            bytes.extend_from_slice(&f.bytes);
            symbols.push(Symbol { name: f.name.clone(), defined: Some((at as u64, f.bytes.len() as u64)) });
            placed.push(at);
        }
        let mut undefined: Vec<String> = functions.iter().flat_map(|f| f.relocs.iter().map(|r| r.symbol.clone())).filter(|n| !symbols.iter().any(|s| &s.name == n)).collect();
        undefined.sort();
        undefined.dedup();
        symbols.extend(undefined.into_iter().map(|name| Symbol { name, defined: None }));
        let mut relocs = Vec::new();
        for (f, &at) in functions.iter().zip(&placed) {
            for r in &f.relocs {
                let symbol = symbols.iter().position(|s| s.name == r.symbol).expect("every symbol listed");
                let offset = at + r.offset;
                clear(&mut bytes, offset, r.kind);
                relocs.push(Reloc { offset: offset as u64, symbol, kind: r.kind });
            }
        }
        if target.word() == 4 && bytes.len() > u32::MAX as usize {
            return Err(Error("a text section past 4 GiB".to_string()));
        }
        Ok(Text { bytes, symbols, relocs })
    }
}

/// Pads `bytes` to the next function's alignment with the target's no-op (`int3` on x86, which
/// nothing falls into): code a disassembler reads as instructions.
fn pad(target: Target, bytes: &mut Vec<u8>) {
    let nop: &[u8] = match target.arch {
        Arch::X86_64 | Arch::X86 => &[0xcc],
        Arch::AArch64 => &[0x1f, 0x20, 0x03, 0xd5],
        Arch::Mips32 | Arch::Mips64 => &[0, 0, 0, 0],
        Arch::Riscv32 => &[0x13, 0, 0, 0],
    };
    while bytes.len() % ALIGN != 0 {
        bytes.extend_from_slice(nop);
    }
}

/// Clears the bits a relocation of `kind` at `at` writes, leaving the rest of the instructions.
fn clear(bytes: &mut [u8], at: usize, kind: RelocKind) {
    let mask = |bytes: &mut [u8], i: usize, keep: u32| {
        let w = u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]) & keep;
        bytes[i..i + 4].copy_from_slice(&w.to_le_bytes());
    };
    match kind {
        RelocKind::Abs64 => bytes[at..at + 8].fill(0),
        RelocKind::Abs32 | RelocKind::Rel32 => bytes[at..at + 4].fill(0),
        RelocKind::Branch26 => mask(bytes, at, 0xfc00_0000),
        RelocKind::MipsHiLo => {
            for i in [0, 4] {
                mask(bytes, at + i, 0xffff_0000);
            }
        }
        RelocKind::MipsAbs64 => {
            for i in [0, 4, 12, 20] {
                mask(bytes, at + i, 0xffff_0000);
            }
        }
        RelocKind::RiscvCall => {
            mask(bytes, at, 0x0000_0fff);
            mask(bytes, at + 4, 0x000f_ffff);
        }
    }
}

/// Appends little-endian integers.
trait Put {
    fn u8(&mut self, v: u8);
    fn u16(&mut self, v: u16);
    fn u32(&mut self, v: u32);
    fn u64(&mut self, v: u64);
    fn align(&mut self, n: usize);
}

impl Put for Vec<u8> {
    fn u8(&mut self, v: u8) {
        self.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.extend_from_slice(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.extend_from_slice(&v.to_le_bytes());
    }
    fn align(&mut self, n: usize) {
        while self.len() % n != 0 {
            self.push(0);
        }
    }
}

/// A string table: NUL-terminated names after a leading NUL (ELF, Mach-O) or a size (COFF).
struct Strings {
    bytes: Vec<u8>,
}

impl Strings {
    fn new(head: &[u8]) -> Strings {
        Strings { bytes: head.to_vec() }
    }
    fn add(&mut self, s: &str) -> u32 {
        let at = self.bytes.len() as u32;
        self.bytes.extend_from_slice(s.as_bytes());
        self.bytes.push(0);
        at
    }
}
