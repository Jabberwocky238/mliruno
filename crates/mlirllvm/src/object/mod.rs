//! Relocatable object files from mlirllvm's machine code (LLVM's `MCObjectWriter`s): ELF for
//! every CPU target, Mach-O for arm64 / x86-64, COFF for x86-64 / arm64. One way: a linker reads
//! them, nothing here reads them back.
//!
//! The module is legalized for the target first (`codegen::legalize`). Its functions go into
//! one text section, each 16-byte aligned; its globals into data, read-only, zero-fill and
//! thread-local sections, its constructors into an init array; the symbols the relocations name
//! and nothing defines are undefined. Each `RelocKind` becomes the format's relocation(s) for it
//! (`MipsHiLo` the `HI16` / `LO16` pair, and so on), the bytes it covers cleared, so that a
//! format whose addends are in place (REL, Mach-O, COFF) reads its addend.

mod coff;
mod elf;
mod macho;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::ir::Error;
#[allow(unused_imports, reason = "with no `target.*` feature nothing emits")]
use crate::codegen::{CodeModel, Emit};
use crate::codegen::{DataKind, Layout, Legal, Linkage, MachineCode, ModuleData, OptLevel, Pairs, RelocKind, VaList, legalize};
use crate::plugin::Registry;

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

/// A compiled module: its functions' machine code and its data.
pub struct Compiled {
    pub code: Vec<MachineCode>,
    pub data: ModuleData,
}

impl Target {
    /// What the target's backend takes (`codegen::legalize`).
    pub fn legal(self) -> Legal {
        let (ptr_bits, reg_bits) = match self.arch {
            Arch::X86_64 | Arch::AArch64 | Arch::Mips64 => (64, 64),
            Arch::X86 | Arch::Mips32 | Arch::Riscv32 => (32, 32),
        };
        let va_list = match (self.arch, self.format) {
            (Arch::X86_64, Format::Elf | Format::MachO) => VaList::Struct { size: 24 },
            (Arch::AArch64, Format::Elf) => VaList::Struct { size: 32 },
            (Arch::X86_64 | Arch::AArch64 | Arch::Mips64, _) => VaList::Pointer { slot: 8, max_align: if self.arch == Arch::Mips64 { 16 } else { 8 } },
            (Arch::X86, _) => VaList::Pointer { slot: 4, max_align: 4 },
            (Arch::Mips32 | Arch::Riscv32, _) => VaList::Pointer { slot: 4, max_align: 8 },
        };
        // o32 and n64 put a two-register scalar on an even register (and an aligned slot); RV32's
        // psABI does for a variadic one
        let pairs = match self.arch {
            Arch::Mips32 | Arch::Mips64 => Pairs::All,
            Arch::Riscv32 => Pairs::Variadic,
            _ => Pairs::None,
        };
        let apple64 = self.arch == Arch::AArch64 && self.format == Format::MachO;
        Legal { ptr_bits, reg_bits, soft_float: self.arch == Arch::Riscv32, va_list, pairs, promote: !apple64, pack_v2f32: self.arch == Arch::X86_64, fma: self.arch == Arch::AArch64, hw_math: self.arch == Arch::AArch64, vectors: false, strict_align: matches!(self.arch, Arch::Mips32 | Arch::Mips64 | Arch::Riscv32) }
    }
}

/// The machine code of every function of `m` and its data, for `target` at `level`, on a copy of
/// the module: its intrinsics checked (`r`'s), its `level`'s passes run (`r`'s), its intrinsics
/// expanded and the module legalized for the target; calls PC-relative where the target has them (`CodeModel::Small`); the functions are
/// compiled on `x`.
#[cfg_attr(not(any(feature = "target.x86_64", feature = "target.aarch64", feature = "target.x86", feature = "target.mips32", feature = "target.mips64", feature = "target.riscv32")), allow(unused_variables, reason = "with no backend nothing runs on the executor"))]
pub fn compile<X: moremath::Executor + Sync>(m: &crate::ir::Module, r: &Registry<'_>, target: Target, level: OptLevel, x: &X) -> Result<Compiled, Error> {
    compile_with(m, r, target, level, x, &crate::codegen::NoInsts)
}

/// [`compile`], the instructions plugins bring (`insts`) encoded where their intrinsics are
/// kept for the target.
#[cfg_attr(not(any(feature = "target.x86_64", feature = "target.aarch64", feature = "target.x86", feature = "target.mips32", feature = "target.mips64", feature = "target.riscv32")), allow(unused_variables, reason = "with no backend nothing runs on the executor"))]
pub fn compile_with<X: moremath::Executor + Sync, I: crate::codegen::Insts + Sync>(
    m: &crate::ir::Module,
    r: &Registry<'_>,
    target: Target,
    level: OptLevel,
    x: &X,
    insts: &I,
) -> Result<Compiled, Error> {
    let mut legal = target.legal();
    // NEON vectors through the DAG selector (the fast selector of `O0` takes the lanes)
    legal.vectors = target.arch == Arch::AArch64 && level != OptLevel::O0;
    let layout = Layout::new(m.datalayout.as_deref().unwrap_or(""), legal.ptr_bits, &m.types);
    let mut m = m.clone();
    let intrinsics = r.intrinsics();
    intrinsics.check(&mut m)?;
    r.passes().level(level).run(&mut m, x);
    // the data of the module the passes made (a string a library call's fold added)
    let data = ModuleData::of(&m, &layout)?;
    intrinsics.lower(&mut m, &legal)?;
    #[allow(unused_variables, reason = "with no `target.*` feature nothing emits")]
    let fs = legalize(&m, &legal, intrinsics)?;
    let code = match target.arch {
        #[cfg(feature = "target.x86_64")]
        Arch::X86_64 => crate::codegen::X86_64Emit { level, code_model: CodeModel::Small, darwin: target.format == Format::MachO }.emit(&fs, x),
        #[cfg(feature = "target.aarch64")]
        Arch::AArch64 => crate::codegen::AArch64Emit { level, code_model: CodeModel::Small, apple: target.format == Format::MachO }.emit(&fs, x),
        #[cfg(feature = "target.x86")]
        Arch::X86 => crate::codegen::X86Emit { optimism: level.into() }.emit(&fs, x),
        #[cfg(feature = "target.mips32")]
        Arch::Mips32 => crate::codegen::Mips32Emit { optimism: level.into() }.emit(&fs, x),
        #[cfg(feature = "target.mips64")]
        Arch::Mips64 => crate::codegen::Mips64Emit { optimism: level.into() }.emit(&fs, x),
        #[cfg(feature = "target.riscv32")]
        Arch::Riscv32 => crate::codegen::Riscv32Emit { optimism: level.into(), insts }.emit(&fs, x),
        #[allow(unreachable_patterns, reason = "one arm per `target.*` feature")]
        arch => Err(Error(format!("the {arch:?} backend is not built in (its `target.*` feature)"))),
    }?;
    Ok(Compiled { code, data })
}

/// An object file of `module` for `target`.
pub fn write(target: Target, module: &Compiled) -> Result<Vec<u8>, Error> {
    let obj = Obj::of(target, module)?;
    match target.format {
        Format::Elf => elf::write(target, &obj),
        Format::MachO => macho::write(target, &obj),
        Format::Coff => coff::write(target, &obj),
    }
}

/// What a section holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Text,
    Data,
    ReadOnly,
    Bss,
    ThreadData,
    ThreadBss,
    /// Mach-O's TLV descriptors (`__thread_vars`): `_tlv_bootstrap`, 0, the initial value.
    ThreadVars,
    InitArray,
    FiniArray,
}

impl Kind {
    fn zerofill(self) -> bool {
        matches!(self, Kind::Bss | Kind::ThreadBss)
    }
}

/// A section the writers lay out: its bytes (none for zero-fill, whose size is `size`), its
/// alignment and relocations.
struct Section {
    kind: Kind,
    bytes: Vec<u8>,
    size: u64,
    align: u64,
    relocs: Vec<Reloc>,
}

/// The sections, symbols and relocations of an object file, in no format's terms.
struct Obj {
    /// `.text` first, then the others that have anything, in `Kind`'s order.
    sections: Vec<Section>,
    /// Defined symbols in the order they are placed, then undefined ones (by name).
    symbols: Vec<Symbol>,
}

struct Symbol {
    /// The name as the object file has it, past the `\\01` of an asm label (`verbatim`).
    name: String,
    /// No C prefix (`_` on Mach-O): the name was given in full (`@"\\01_fputs"`).
    verbatim: bool,
    /// Section, offset and size; `None`: undefined.
    defined: Option<(usize, u64, u64)>,
    linkage: Linkage,
    func: bool,
    tls: bool,
}

struct Reloc {
    offset: u64,
    symbol: usize,
    kind: RelocKind,
    addend: i64,
}

/// Each function's alignment in the section.
const ALIGN: usize = 16;

impl Obj {
    fn of(target: Target, m: &Compiled) -> Result<Obj, Error> {
        let word = target.word();
        let mut sections: Vec<Section> = Vec::new();
        let mut symbols: Vec<Symbol> = Vec::new();
        let mut text = Section { kind: Kind::Text, bytes: Vec::new(), size: 0, align: ALIGN as u64, relocs: Vec::new() };
        // (section kind, offset, relocation) until the symbols are known
        let mut pending: Vec<(Kind, u64, String, RelocKind, i64)> = Vec::new();
        for f in &m.code {
            if symbols.iter().any(|s| s.name == label(&f.name).0) {
                return Err(Error(format!("@{} is defined twice", f.name)));
            }
            pad(target, &mut text.bytes);
            let at = text.bytes.len();
            text.bytes.extend_from_slice(&f.bytes);
            let linkage = m.data.functions.get(&f.name).copied().unwrap_or(Linkage::Global);
            let (name, verbatim) = label(&f.name);
            symbols.push(Symbol { name, verbatim, defined: Some((0, at as u64, f.bytes.len() as u64)), linkage, func: true, tls: false });
            for r in &f.relocs {
                pending.push((Kind::Text, (at + r.offset) as u64, r.symbol.clone(), r.kind, 0));
            }
        }
        text.size = text.bytes.len() as u64;
        sections.push(text);
        let abs = if word == 8 { RelocKind::Abs64 } else { RelocKind::Abs32 };
        let kinds = [Kind::Data, Kind::ReadOnly, Kind::Bss, Kind::ThreadData, Kind::ThreadBss];
        for kind in kinds {
            let mut sec = Section { kind, bytes: Vec::new(), size: 0, align: 1, relocs: Vec::new() };
            for d in &m.data.data {
                let k = match d.kind {
                    DataKind::Data => Kind::Data,
                    DataKind::ReadOnly => Kind::ReadOnly,
                    DataKind::Bss => Kind::Bss,
                    DataKind::ThreadData => Kind::ThreadData,
                    DataKind::ThreadBss => Kind::ThreadBss,
                };
                if k != kind {
                    continue;
                }
                if symbols.iter().any(|s| s.name == label(&d.name).0) {
                    return Err(Error(format!("@{} is defined twice", d.name)));
                }
                sec.align = sec.align.max(d.align);
                let at = sec.size.next_multiple_of(d.align.max(1));
                sec.size = at + d.size;
                if !kind.zerofill() {
                    sec.bytes.resize(at as usize, 0);
                    sec.bytes.extend_from_slice(&d.bytes);
                    sec.bytes.resize(sec.size as usize, 0);
                }
                for r in &d.relocs {
                    pending.push((kind, at + r.offset, r.symbol.clone(), abs, r.addend));
                }
                symbols.push(Symbol { name: label(&d.name).0, verbatim: label(&d.name).1, defined: Some((usize::MAX, at, d.size)), linkage: d.linkage, func: false, tls: matches!(kind, Kind::ThreadData | Kind::ThreadBss) });
            }
            if sec.size > 0 {
                let index = sections.len();
                for s in symbols.iter_mut() {
                    if let Some((i @ usize::MAX, _, _)) = &mut s.defined {
                        *i = index;
                    }
                }
                sections.push(sec);
            }
        }
        if target.format == Format::MachO && symbols.iter().any(|s| s.tls && s.defined.is_some()) {
            // Mach-O: each `thread_local` is a descriptor; its bytes are `<name>$tlv$init`.
            let index = sections.len();
            let mut sec = Section { kind: Kind::ThreadVars, bytes: Vec::new(), size: 0, align: 8, relocs: Vec::new() };
            let mut vars = Vec::new();
            for s in symbols.iter_mut().filter(|s| s.tls && s.defined.is_some()) {
                let init = format!("{}$tlv$init", s.name);
                let name = core::mem::replace(&mut s.name, init);
                let at = sec.bytes.len() as u64;
                sec.bytes.extend_from_slice(&[0; 24]);
                pending.push((Kind::ThreadVars, at, String::from("_tlv_bootstrap"), RelocKind::Abs64, 0));
                pending.push((Kind::ThreadVars, at + 16, s.name.clone(), RelocKind::Abs64, 0));
                vars.push(Symbol { name, verbatim: s.verbatim, defined: Some((index, at, 24)), linkage: s.linkage, func: false, tls: false });
                s.linkage = Linkage::Local;
            }
            sec.size = sec.bytes.len() as u64;
            symbols.extend(vars);
            sections.push(sec);
        }
        for (kind, list) in [(Kind::InitArray, &m.data.ctors), (Kind::FiniArray, &m.data.dtors)] {
            if list.is_empty() {
                continue;
            }
            let mut sec = Section { kind, bytes: alloc::vec![0; word * list.len()], size: (word * list.len()) as u64, align: word as u64, relocs: Vec::new() };
            sec.size = sec.bytes.len() as u64;
            for (i, f) in list.iter().enumerate() {
                pending.push((kind, (i * word) as u64, f.clone(), abs, 0));
            }
            sections.push(sec);
        }
        for p in pending.iter_mut() {
            let (n, v) = label(&p.2);
            if v {
                p.2 = alloc::format!("\u{1}{n}");
            }
        }
        let mut undefined: Vec<String> = pending.iter().map(|p| p.2.clone()).filter(|n| !symbols.iter().any(|s| s.name == label(n).0)).collect();
        undefined.sort();
        undefined.dedup();
        symbols.extend(undefined.into_iter().map(|name| {
            let tls = m.data.thread_locals.contains(&name);
            let (name, verbatim) = label(&name);
            Symbol { name, verbatim, defined: None, linkage: Linkage::Global, func: false, tls }
        }));
        for (kind, offset, name, rk, addend) in pending {
            let name = label(&name).0;
            let symbol = symbols.iter().position(|s| s.name == name).expect("every symbol listed");
            let sec = sections.iter_mut().find(|s| s.kind == kind).expect("the section");
            clear(target, &mut sec.bytes, offset as usize, rk);
            sec.relocs.push(Reloc { offset, symbol, kind: rk, addend });
        }
        if word == 4 && sections.iter().any(|s| s.size > u64::from(u32::MAX)) {
            return Err(Error("a section past 4 GiB".to_string()));
        }
        Ok(Obj { sections, symbols })
    }

    fn defined(&self, symbol: usize) -> bool {
        self.symbols[symbol].defined.is_some()
    }
}

/// A symbol's name in the object file, and whether it is an asm label given in full (LLVM's
/// `\\01` prefix: no C prefix added).
fn label(name: &str) -> (String, bool) {
    match name.strip_prefix('\u{1}').or_else(|| name.strip_prefix("\\01")) {
        Some(rest) => (String::from(rest), true),
        None => (String::from(name), false),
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
    while !bytes.len().is_multiple_of(ALIGN) {
        bytes.extend_from_slice(nop);
    }
}

/// Clears the bits a relocation of `kind` at `at` writes, leaving the rest of the instructions.
fn clear(target: Target, bytes: &mut [u8], at: usize, kind: RelocKind) {
    let mask = |bytes: &mut [u8], i: usize, keep: u32| {
        let w = u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]) & keep;
        bytes[i..i + 4].copy_from_slice(&w.to_le_bytes());
    };
    let or = |bytes: &mut [u8], i: usize, bits: u32| {
        let w = u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]) | bits;
        bytes[i..i + 4].copy_from_slice(&w.to_le_bytes());
    };
    match kind {
        RelocKind::Abs64 => bytes[at..at + 8].fill(0),
        RelocKind::Abs32 | RelocKind::Rel32 => bytes[at..at + 4].fill(0),
        RelocKind::Branch26 => mask(bytes, at, 0xfc00_0000),
        // `HI16` / `HIGHER` / `HIGHEST` count on the parts below each being added sign-extended
        // (`addiu`, `daddiu`), as a linker computes them: the `ori` of `li` becomes that.
        RelocKind::MipsHiLo => {
            mask(bytes, at, 0xffff_0000);
            mask(bytes, at + 4, 0x03ff_0000);
            let add = if target.arch == Arch::Mips64 { 0x19 } else { 0x09 };
            or(bytes, at + 4, add << 26);
        }
        RelocKind::MipsAbs64 => {
            mask(bytes, at, 0xffff_0000);
            for i in [4, 12, 20] {
                mask(bytes, at + i, 0x03ff_0000);
                or(bytes, at + i, 0x19 << 26);
            }
        }
        RelocKind::RiscvCall | RelocKind::RiscvHiLo => {
            mask(bytes, at, 0x0000_0fff);
            mask(bytes, at + 4, 0x000f_ffff);
        }
        // `adrp`'s immediate, the `ldr` / `add` offset
        RelocKind::AdrpLdr => {
            mask(bytes, at, 0x9f00_001f);
            mask(bytes, at + 4, 0xffc0_03ff);
        }
        RelocKind::GotPcRel => bytes[at..at + 4].fill(0),
        RelocKind::Tls => match (target.arch, target.format) {
            (Arch::AArch64, Format::MachO) => {
                mask(bytes, at, 0x9f00_001f);
                mask(bytes, at + 4, 0xffc0_03ff);
            }
            (Arch::AArch64, _) => {
                mask(bytes, at, 0xffc0_03ff);
                mask(bytes, at + 4, 0xffc0_03ff);
            }
            (Arch::Mips32 | Arch::Mips64, _) => {
                mask(bytes, at, 0xffff_0000);
                mask(bytes, at + 4, 0xffff_0000);
            }
            (Arch::Riscv32, _) => {
                mask(bytes, at, 0x0000_0fff);
                mask(bytes, at + 4, 0x000f_ffff);
            }
            _ => bytes[at..at + 4].fill(0),
        },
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
        while !self.len().is_multiple_of(n) {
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

#[cfg(all(test, feature = "target.riscv32"))]
mod tests {
    use super::{OptLevel, Registry, Target, compile, write};

    /// `printf("hi\n")` is `puts("hi")` at `O2`: the string the pass adds is in the object file.
    #[test]
    fn a_string_a_pass_adds_is_data() {
        let src = "@.s = private constant [4 x i8] c\"hi\\0A\\00\"\ndeclare i32 @printf(ptr, ...)\ndefine i32 @main() {\n  %1 = call i32 (ptr, ...) @printf(ptr @.s)\n  ret i32 0\n}\n";
        let m = crate::ir::parse(src).unwrap();
        let target = Target::parse("riscv32-unknown-linux-gnu").unwrap();
        let compiled = compile(&m, &Registry::builtin(), target, OptLevel::O2, &moremath::ThreadSingle).unwrap();
        let obj = write(target, &compiled).unwrap();
        assert!(obj.windows(3).any(|w| w == b"hi\0"), "no \"hi\" in the object file");
    }
}
