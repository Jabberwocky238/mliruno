//! `uno-readelf` 的输出（对应 llvm-readelf 的 GNU 风格）：[`ElfFile`] 的 `readelf_*` 方法各写一部分进字符串，
//! 工具只管命令行与把结果打印出来。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Write;

use super::{Aarch64, ElfFile, ElfSection, ElfSegment, ElfSymbol, I386, Riscv, X86_64, reloc_name};

const SHT_SYMTAB: u32 = 2;
const SHT_RELA: u32 = 4;
const SHT_REL: u32 = 9;
const SHT_DYNSYM: u32 = 11;
const SHT_NOBITS: u32 = 8;
const SHT_DYNAMIC: u32 = 6;
const SHT_GROUP: u32 = 17;
const PT_INTERP: u32 = 3;

const EM_386: u16 = I386::EM;
const EM_X86_64: u16 = X86_64::EM;
const EM_AARCH64: u16 = Aarch64::EM;
const EM_RISCV: u16 = Riscv::EM;

impl ElfFile {
    /// 文件头（`-h`），写进 `out`（与 llvm-readelf 的 GNU 风格相同）
    pub fn readelf_file_header(&self, out: &mut String) {
        let e = self;
        let h = e.header();
        let ident: Vec<String> = h.ident.iter().map(|b| format!("{b:02x}")).collect();
        _ = writeln!(out, "ELF Header:");
        _ = writeln!(out, "  Magic:   {}", ident.join(" "));
        _ = writeln!(out, "  Class:                             {}", if h.class64 { "ELF64" } else { "ELF32" });
        _ = writeln!(out, "  Data:                              2's complement, {} endian", if h.big_endian { "big" } else { "little" });
        _ = writeln!(out, "  Version:                           {} (current)", h.ident[6]);
        _ = writeln!(out, "  OS/ABI:                            {}", osabi_name(h.ident[7]));
        _ = writeln!(out, "  ABI Version:                       {}", h.ident[8]);
        _ = writeln!(out, "  Type:                              {}", file_type(h.kind));
        _ = writeln!(out, "  Machine:                           {}", machine_name(h.machine));
        _ = writeln!(out, "  Version:                           {:#x}", h.version);
        _ = writeln!(out, "  Entry point address:               {:#x}", h.entry);
        _ = writeln!(out, "  Start of program headers:          {} (bytes into file)", h.phoff);
        _ = writeln!(out, "  Start of section headers:          {} (bytes into file)", h.shoff);
        _ = writeln!(out, "  Flags:                             {:#x}{}", h.flags, header_flags(e));
        _ = writeln!(out, "  Size of this header:               {} (bytes)", h.ehsize);
        _ = writeln!(out, "  Size of program headers:           {} (bytes)", h.phentsize);
        _ = writeln!(out, "  Number of program headers:         {}", e.segments().len());
        _ = writeln!(out, "  Size of section headers:           {} (bytes)", h.shentsize);
        _ = writeln!(out, "  Number of section headers:         {}", e.sections().len());
        _ = writeln!(out, "  Section header string table index: {}", h.shstrndx);
    }

    /// 节头表（`-S`），写进 `out`（与 llvm-readelf 的 GNU 风格相同）
    pub fn readelf_sections(&self, out: &mut String) {
        let e = self;
        _ = writeln!(out, "There are {} section headers, starting at offset {:#x}:", e.sections().len(), e.header().shoff);
        out.push('\n');
        _ = writeln!(out, "Section Headers:");
        if e.header().class64 {
            _ = writeln!(out, "  [Nr] Name              Type            Address          Off    Size   ES Flg Lk Inf Al");
        } else {
            _ = writeln!(out, "  [Nr] Name              Type            Address  Off    Size   ES Flg Lk Inf Al");
        }
        for (i, s) in e.sections().iter().enumerate() {
            _ = writeln!(out, 
                "  [{i:>2}] {:<17} {:<15} {} {:06x} {:06x} {:02x} {:>3} {:>2} {:>3} {:>2}",
                e.sections()[i].name,
                section_type(e.header().machine, s.kind),
                hex_addr(e, s.addr),
                s.offset,
                s.size,
                s.entsize,
                section_flags(s.flags),
                s.link,
                s.info,
                s.align
            );
        }
        _ = writeln!(out, "Key to Flags:");
        _ = writeln!(out, "  W (write), A (alloc), X (execute), M (merge), S (strings), I (info),");
        _ = writeln!(out, "  L (link order), O (extra OS processing required), G (group), T (TLS),");
        _ = writeln!(out, "  C (compressed), x (unknown), o (OS specific), E (exclude),");
        let extra = match e.header().machine {
            EM_AARCH64 => "y (purecode), ",
            EM_X86_64 => "l (large), ",
            _ => "",
        };
        _ = writeln!(out, "  R (retain), {extra}p (processor specific)");
    }

    /// 程序头与节→段映射（`-l`），写进 `out`（与 llvm-readelf 的 GNU 风格相同）
    pub fn readelf_segments(&self, out: &mut String) -> Result<(), String> {
        let e = self;
        if e.segments().is_empty() {
            out.push('\n');
            _ = writeln!(out, "There are no program headers in this file.");
            print_mapping(e, out);
            return Ok(());
        }
        {
            out.push('\n');
            _ = writeln!(out, "Elf file type is {}", file_type(e.header().kind));
            _ = writeln!(out, "Entry point {:#x}", e.header().entry);
            _ = writeln!(out, "There are {} program headers, starting at offset {}", e.segments().len(), e.header().phoff);
        }
        out.push('\n');
        _ = writeln!(out, "Program Headers:");
        if e.header().class64 {
            _ = writeln!(out, "  Type           Offset   VirtAddr           PhysAddr           FileSiz  MemSiz   Flg Align");
        } else {
            _ = writeln!(out, "  Type           Offset   VirtAddr   PhysAddr   FileSiz MemSiz  Flg Align");
        }
        for p in e.segments() {
            let flg: String = [(4, 'R'), (2, 'W'), (1, 'E')].iter().map(|&(b, c)| if p.flags & b != 0 { c } else { ' ' }).collect();
            if e.header().class64 {
                _ = writeln!(out, 
                    "  {:<14} 0x{:06x} 0x{:016x} 0x{:016x} 0x{:06x} 0x{:06x} {flg} {:#x}",
                    segment_type(p.kind),
                    p.offset,
                    p.vaddr,
                    p.paddr,
                    p.filesz,
                    p.memsz,
                    p.align
                );
            } else {
                _ = writeln!(out, 
                    "  {:<14} 0x{:06x} 0x{:08x} 0x{:08x} 0x{:05x} 0x{:05x} {flg} {:#x}",
                    segment_type(p.kind),
                    p.offset,
                    p.vaddr,
                    p.paddr,
                    p.filesz,
                    p.memsz,
                    p.align
                );
            }
            if p.kind == PT_INTERP {
                let path = e.raw(p.offset, p.filesz).ok_or("PT_INTERP 越界")?;
                let end = path.iter().position(|&b| b == 0).unwrap_or(path.len());
                _ = writeln!(out, "      [Requesting program interpreter: {}]", String::from_utf8_lossy(&path[..end]));
            }
        }
        print_mapping(e, out);
        Ok(())
    }

    /// 符号表（`-s`，`.symtab` 与 `.dynsym`），写进 `out`（与 llvm-readelf 的 GNU 风格相同）
    pub fn readelf_symbols(&self, out: &mut String) -> Result<(), String> {
        let e = self;
        for (i, sec) in e.sections().iter().enumerate() {
            if sec.kind != SHT_SYMTAB && sec.kind != SHT_DYNSYM {
                continue;
            }
            let syms = e.symbol_table(i).map_err(|x| x.to_string())?;
            out.push('\n');
            _ = writeln!(out, "Symbol table '{}' contains {} entries:", e.sections()[i].name, syms.len());
            if e.header().class64 {
                _ = writeln!(out, "   Num:    Value          Size Type    Bind   Vis       Ndx Name");
            } else {
                _ = writeln!(out, "   Num:    Value  Size Type    Bind   Vis       Ndx Name");
            }
            for (n, s) in syms.iter().enumerate() {
                _ = writeln!(out, 
                    "{n:>6}: {} {:>5} {:<7} {:<6} {:<9} {:>3} {}",
                    hex_addr(e, s.value),
                    s.size,
                    symbol_type(s.kind),
                    symbol_bind(s.bind),
                    symbol_vis(s.other),
                    symbol_ndx(s.shndx),
                    e.symbol_name(s)
                );
            }
        }
        Ok(())
    }

    /// 重定位（`-r`），写进 `out`（与 llvm-readelf 的 GNU 风格相同）
    pub fn readelf_relocs(&self, out: &mut String) -> Result<(), String> {
        let e = self;
        let mut any = false;
        for (i, sec) in e.sections().iter().enumerate() {
            if sec.kind != SHT_REL && sec.kind != SHT_RELA {
                continue;
            }
            any = true;
            let rela = sec.kind == SHT_RELA;
            let rels = e.rel_table(i).map_err(|x| x.to_string())?;
            let count = rels.len();
            let syms: Vec<ElfSymbol> = match e.sections().get(sec.link as usize) {
                Some(st) if st.kind == SHT_SYMTAB || st.kind == SHT_DYNSYM => e.symbol_table(sec.link as usize).map_err(|x| x.to_string())?,
                _ => Vec::new(),
            };
            let c64 = e.header().class64;
            out.push('\n');
            _ = writeln!(out, "Relocation section '{}' at offset {:#x} contains {count} entries:", e.sections()[i].name, sec.offset);
            match (c64, rela) {
                (true, true) => _ = writeln!(out, "    Offset             Info             Type               Symbol's Value  Symbol's Name + Addend"),
                (true, false) => _ = writeln!(out, "    Offset             Info             Type               Symbol's Value  Symbol's Name"),
                (false, true) => _ = writeln!(out, " Offset     Info    Type                Sym. Value  Symbol's Name + Addend"),
                (false, false) => _ = writeln!(out, " Offset     Info    Type                Sym. Value  Symbol's Name"),
            }
            for r in rels {
                let (offset, sym, kind) = (r.offset, r.sym as usize, r.r_type);
                let info = if c64 { (sym as u64) << 32 | u64::from(kind) } else { (sym as u64) << 8 | u64::from(kind & 0xff) };
                let addend = r.addend.unwrap_or(0);
                // 各字段按固定列对齐（同 llvm-readelf），溢出时至少空一格
                let cols: [usize; 4] = if e.header().class64 { [18, 35, 58, 69] } else { [10, 19, 42, 53] };
                let mut line = if e.header().class64 { format!("{offset:016x}") } else { format!("{offset:08x}") };
                pad_to(&mut line, cols[0]);
                line.push_str(&if e.header().class64 { format!("{info:016x}") } else { format!("{info:08x}") });
                pad_to(&mut line, cols[1]);
                line.push_str(&reloc_name(e.header().machine, kind).map_or_else(|| format!("Unknown ({kind})"), str::to_string));
                pad_to(&mut line, cols[2]);
                let s = if sym != 0 { syms.get(sym) } else { None };
                if let Some(s) = s {
                    line.push_str(&hex_addr(e, s.value));
                }
                pad_to(&mut line, cols[3]);
                match s {
                    Some(s) => {
                        line.push_str(&e.symbol_name(s));
                        if rela {
                            line.push_str(&if addend < 0 { format!(" - {:x}", addend.unsigned_abs()) } else { format!(" + {addend:x}") });
                        }
                    }
                    None if rela => line.push_str(&if addend < 0 { format!("-{:x}", addend.unsigned_abs()) } else { format!("{addend:x}") }),
                    None => {}
                }
                _ = writeln!(out, "{line}");
            }
        }
        if !any {
            out.push('\n');
            _ = writeln!(out, "There are no relocations in this file.");
        }
        Ok(())
    }

    /// 节组（`-g`，COMDAT 等），写进 `out`（与 llvm-readelf 的 GNU 风格相同）
    pub fn readelf_groups(&self, out: &mut String) -> Result<(), String> {
        let e = self;
        let mut any = false;
        for (i, g) in e.sections().iter().enumerate().filter(|(_, s)| s.kind == SHT_GROUP) {
            let words: Vec<u32> = e.raw(g.offset, g.size).ok_or("节组内容越界")?.chunks_exact(4).map(|w| {
                let w = [w[0], w[1], w[2], w[3]];
                if e.header().big_endian { u32::from_be_bytes(w) } else { u32::from_le_bytes(w) }
            }).collect();
            let syms = e.symbol_table(g.link as usize).map_err(|x| x.to_string())?;
            let sig = syms.get(g.info as usize).map(|s| e.symbol_name(s)).unwrap_or_default();
            let kind = if words.first().is_some_and(|w| w & 1 != 0) { "COMDAT" } else { "(unknown)" };
            let members = words.get(1..).unwrap_or_default();
            out.push('\n');
            _ = writeln!(out, "{kind} group section [{i:>5}] `{}' [{sig}] contains {} sections:", g.name, members.len());
            _ = writeln!(out, "   [Index]    Name");
            for &m in members {
                let name = e.sections().get(m as usize).map_or("", |s| s.name.as_str());
                _ = writeln!(out, "   [{m:>5}]   {name}");
            }
            any = true;
        }
        if !any {
            _ = writeln!(out, "There are no section groups in this file.");
        }
        Ok(())
    }

    /// 第 `i` 节的十六进制转储（`-x`；`NOBITS` 只有标题），写进 `out`（与 llvm-readelf 的 GNU 风格相同）
    pub fn readelf_hex(&self, i: usize, out: &mut String) -> Result<(), String> {
        let e = self;
        let s = &e.sections()[i];
        out.push('\n');
        _ = writeln!(out, "Hex dump of section '{}':", s.name);
        if s.kind == SHT_NOBITS {
            return Ok(());
        }
        let data = e.raw(s.offset, s.size).ok_or("节内容越界")?;
        for (n, line) in data.chunks(16).enumerate() {
            let mut hex = String::new();
            for (k, word) in line.chunks(4).enumerate() {
                if k > 0 {
                    hex.push(' ');
                }
                hex.extend(word.iter().map(|b| format!("{b:02x}")));
            }
            let text: String = line.iter().map(|&b| if b.is_ascii_graphic() || b == b' ' { b as char } else { '.' }).collect();
            _ = writeln!(out, "0x{:08x} {hex:<35} {text}", s.addr + 16 * n as u64);
        }
        Ok(())
    }

    /// aarch64 的内存标签信息（`-a` 时；没有动态段时只有这两行）
    pub fn readelf_memtag(&self, out: &mut String) {
        if self.header().machine == EM_AARCH64 && !self.sections().iter().any(|s| s.kind == SHT_DYNAMIC) {
            out.push_str("Memtag Dynamic Entries:\n");
            out.push_str("    < none found >\n");
        }
    }

    /// 按节名或编号找节（`-x` 的参数）
    pub fn readelf_find_section(&self, which: &str) -> Option<usize> {
        find_section(self, which)
    }
}

fn file_type(t: u16) -> String {
    match t {
        0 => "NONE (No file type)".to_string(),
        1 => "REL (Relocatable file)".to_string(),
        2 => "EXEC (Executable file)".to_string(),
        3 => "DYN (Shared object file)".to_string(),
        4 => "CORE (Core file)".to_string(),
        _ => format!("<unknown>: {t:#x}"),
    }
}

fn machine_name(m: u16) -> String {
    match m {
        0 => "None".to_string(),
        EM_386 => "Intel 80386".to_string(),
        8 => "MIPS R3000".to_string(),
        20 => "PowerPC".to_string(),
        21 => "PowerPC64".to_string(),
        40 => "ARM".to_string(),
        EM_X86_64 => "Advanced Micro Devices X86-64".to_string(),
        EM_AARCH64 => "AArch64".to_string(),
        EM_RISCV => "RISC-V".to_string(),
        258 => "LoongArch".to_string(),
        _ => format!("<unknown>: {m:#x}"),
    }
}

fn osabi_name(a: u8) -> String {
    match a {
        0 => "UNIX - System V".to_string(),
        3 => "UNIX - GNU".to_string(),
        9 => "UNIX - FreeBSD".to_string(),
        _ => format!("<unknown: {a:x}>"),
    }
}

fn section_type(machine: u16, t: u32) -> String {
    let s = match t {
        0 => "NULL",
        1 => "PROGBITS",
        2 => "SYMTAB",
        3 => "STRTAB",
        4 => "RELA",
        5 => "HASH",
        6 => "DYNAMIC",
        7 => "NOTE",
        8 => "NOBITS",
        9 => "REL",
        10 => "SHLIB",
        11 => "DYNSYM",
        14 => "INIT_ARRAY",
        15 => "FINI_ARRAY",
        16 => "PREINIT_ARRAY",
        17 => "GROUP",
        18 => "SYMTAB_SHNDX",
        19 => "RELR",
        0x6fff_fff6 => "GNU_HASH",
        0x6fff_fffd => "VERDEF",
        0x6fff_fffe => "VERNEED",
        0x6fff_ffff => "VERSYM",
        0x6fff_4c03 => "LLVM_ADDRSIG",
        0x7000_0003 if machine == EM_RISCV => "RISCV_ATTRIBUTES",
        0x7000_0001 if machine == EM_X86_64 => "X86_64_UNWIND",
        0x7000_0003 if machine == EM_AARCH64 => "AARCH64_ATTRIBUTES",
        _ => return format!("0x{t:x}: <unknown>"),
    };
    s.to_string()
}

fn section_flags(f: u64) -> String {
    let table = [
        (0x1, 'W'),
        (0x2, 'A'),
        (0x4, 'X'),
        (0x10, 'M'),
        (0x20, 'S'),
        (0x40, 'I'),
        (0x80, 'L'),
        (0x100, 'O'),
        (0x200, 'G'),
        (0x400, 'T'),
        (0x800, 'C'),
        (0x8000_0000, 'E'),
        (0x0020_0000, 'R'),
    ];
    let mut s: String = table.iter().filter(|&&(bit, _)| f & bit != 0).map(|&(_, c)| c).collect();
    let known: u64 = table.iter().map(|&(b, _)| b).sum();
    if f & 0x0ff0_0000 & !known != 0 {
        s.push('o');
    }
    if f & 0xf000_0000 & !0x8000_0000 != 0 {
        s.push('p');
    }
    if f & !(known | 0xfff0_0000) != 0 {
        s.push('x');
    }
    s
}

fn segment_type(t: u32) -> String {
    let s = match t {
        0 => "NULL",
        1 => "LOAD",
        2 => "DYNAMIC",
        PT_INTERP => "INTERP",
        4 => "NOTE",
        5 => "SHLIB",
        6 => "PHDR",
        7 => "TLS",
        0x6474_e550 => "GNU_EH_FRAME",
        0x6474_e551 => "GNU_STACK",
        0x6474_e552 => "GNU_RELRO",
        0x6474_e553 => "GNU_PROPERTY",
        0x7000_0003 => "RISCV_ATTRIBUTES",
        _ => return format!("{t:#x}"),
    };
    s.to_string()
}

fn symbol_type(t: u8) -> String {
    let s = match t {
        0 => "NOTYPE",
        1 => "OBJECT",
        2 => "FUNC",
        3 => "SECTION",
        4 => "FILE",
        5 => "COMMON",
        6 => "TLS",
        10 => "IFUNC",
        _ => return format!("<unknown>: {t:x}"),
    };
    s.to_string()
}

fn symbol_bind(b: u8) -> String {
    let s = match b {
        0 => "LOCAL",
        1 => "GLOBAL",
        2 => "WEAK",
        10 => "UNIQUE",
        _ => return format!("<unknown>: {b:x}"),
    };
    s.to_string()
}

fn symbol_vis(v: u8) -> String {
    ["DEFAULT", "INTERNAL", "HIDDEN", "PROTECTED"][usize::from(v & 3)].to_string()
}

fn symbol_ndx(n: u32) -> String {
    // 保留值在读入时放到了 32 位的最高处，其余都是真实下标
    let Some(r) = n.checked_sub(0xffff_0000) else {
        return if n == 0 { "UND".to_string() } else { n.to_string() };
    };
    match r {
        0xfff1 => "ABS".to_string(),
        0xfff2 => "COM".to_string(),
        0xffff => "XIND".to_string(),
        _ => format!("RSV[{r:#x}]"),
    }
}

/// 地址宽度的十六进制（ELF32 8 位，ELF64 16 位）
fn hex_addr(e: &ElfFile, v: u64) -> String {
    if e.header().class64 { format!("{v:016x}") } else { format!("{v:08x}") }
}


/// `e_flags` 的解释（RISC-V）
fn header_flags(e: &ElfFile) -> String {
    let (machine, flags) = (e.header().machine, e.header().flags);
    if machine != EM_RISCV {
        return String::new();
    }
    let mut parts = Vec::new();
    if flags & 1 != 0 {
        parts.push("RVC");
    }
    match (flags >> 1) & 3 {
        0 => {}
        1 => parts.push("single-float ABI"),
        2 => parts.push("double-float ABI"),
        _ => parts.push("quad-float ABI"),
    }
    if flags & 8 != 0 {
        parts.push("RVE");
    }
    if flags & 0x10 != 0 {
        parts.push("TSO");
    }
    if parts.is_empty() { String::new() } else { format!(", {}", parts.join(", ")) }
}



/// 节→段映射；不属于任何段的节列在 None 行
fn print_mapping(e: &ElfFile, out: &mut String) {
    out.push('\n');
    _ = writeln!(out, " Section to Segment mapping:");
    _ = writeln!(out, "  Segment Sections...");
    let mut mapped = vec![false; e.sections().len()];
    for (n, p) in e.segments().iter().enumerate() {
        let mut names = String::new();
        for (i, s) in e.sections().iter().enumerate() {
            if section_in_segment(s, p) {
                mapped[i] = true;
                names.push_str(&s.name);
                names.push(' ');
            }
        }
        _ = writeln!(out, "   {n:02}     {names}");
    }
    let rest: String = e.sections().iter().enumerate().skip(1).filter(|&(i, _)| !mapped[i]).map(|(_, s)| s.name.clone() + " ").collect();
    _ = writeln!(out, "   None   {rest}");
}

/// 节是否落在段里：占内存的节按地址判断，其余按文件偏移判断；`.tbss` 只属于 PT_TLS
fn section_in_segment(s: &ElfSection, p: &ElfSegment) -> bool {
    if s.flags & 2 == 0 {
        return p.kind != 1 && s.kind != SHT_NOBITS && s.size != 0 && s.offset >= p.offset && s.offset + s.size <= p.offset + p.filesz;
    }
    if s.flags & 0x400 != 0 && s.kind == SHT_NOBITS && p.kind != 7 {
        return false;
    }
    let seg_end = p.vaddr + p.memsz;
    s.addr >= p.vaddr && s.addr + s.size <= seg_end && (s.size != 0 || s.addr < seg_end)
}




/// 补空格到第 `col` 列；已经到达或超过时空一格
fn pad_to(line: &mut String, col: usize) {
    let n = col.saturating_sub(line.chars().count()).max(1);
    line.extend(std::iter::repeat_n(' ', n));
}

/// 按节名或编号找节
fn find_section(e: &ElfFile, which: &str) -> Option<usize> {
    match which.parse::<usize>() {
        Ok(n) if n < e.sections().len() => Some(n),
        _ => e.sections().iter().position(|s| s.name == which),
    }
}

