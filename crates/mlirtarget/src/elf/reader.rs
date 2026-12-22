//! 读 ELF 文件：文件头、节头、程序头、符号表、重定位、COMDAT 节组。32 / 64 位，小端 / 大端，任意文件类型与机器。
//!
//! 链接器（只收与目标相符的 `ET_REL`，自己检查）与命令行工具 `readelf` 共用。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::TargetError;

pub(crate) const SHT_SYMTAB: u32 = 2;
pub(crate) const SHT_RELA: u32 = 4;
pub(crate) const SHT_NOBITS: u32 = 8;
pub(crate) const SHT_REL: u32 = 9;
pub(crate) const SHT_GROUP: u32 = 17;
const GRP_COMDAT: u64 = 1;
pub(crate) const SHF_ALLOC: u64 = 0x2;
pub(crate) const SHF_TLS: u64 = 0x400;
const SHT_SYMTAB_SHNDX: u32 = 18;
pub(crate) const SHN_UNDEF: u32 = 0;
/// 16 位字段里 0xFF00 起是保留值；读进来放到 32 位的最高处，不和扩展编号的真实下标（可以大于 0xFF00）相混
const SHN_LORESERVE: u32 = 0xFF00;
const RESERVED: u32 = 0xFFFF_0000;
pub(crate) const SHN_ABS: u32 = RESERVED | 0xFFF1;
pub(crate) const SHN_COMMON: u32 = RESERVED | 0xFFF2;
const SHN_XINDEX: u32 = 0xFFFF;
pub(crate) const STB_LOCAL: u8 = 0;
pub(crate) const STB_GLOBAL: u8 = 1;
pub(crate) const STB_WEAK: u8 = 2;
pub(crate) const STT_SECTION: u8 = 3;
pub(crate) const STT_TLS: u8 = 6;

/// ELF 文件头
#[derive(Debug, Clone)]
pub struct ElfHeader {
    /// `e_ident` 的 16 字节
    pub(crate) ident: [u8; 16],
    /// ELFCLASS64
    pub(crate) class64: bool,
    pub(crate) big_endian: bool,
    /// `e_type`（1 = REL，2 = EXEC，3 = DYN，4 = CORE）
    pub(crate) kind: u16,
    pub(crate) machine: u16,
    pub(crate) version: u32,
    pub(crate) entry: u64,
    pub(crate) phoff: u64,
    pub(crate) shoff: u64,
    pub(crate) flags: u32,
    pub(crate) ehsize: u16,
    pub(crate) phentsize: u16,
    pub(crate) shentsize: u16,
    /// 节名字符串表的下标（已按 0 号节头处理 `SHN_XINDEX`）
    pub(crate) shstrndx: u32,
}

/// 节头（名字已从节名字符串表取出）
#[derive(Debug, Clone)]
pub struct ElfSection {
    pub(crate) name: String,
    /// `sh_type`
    pub(crate) kind: u32,
    pub(crate) flags: u64,
    pub(crate) addr: u64,
    pub(crate) offset: u64,
    pub(crate) size: u64,
    pub(crate) link: u32,
    pub(crate) info: u32,
    /// `sh_addralign`，原样（可能为 0）
    pub(crate) align: u64,
    pub(crate) entsize: u64,
}

/// 程序头
#[derive(Debug, Clone)]
pub struct ElfSegment {
    /// `p_type`
    pub(crate) kind: u32,
    pub(crate) flags: u32,
    pub(crate) offset: u64,
    pub(crate) vaddr: u64,
    pub(crate) paddr: u64,
    pub(crate) filesz: u64,
    pub(crate) memsz: u64,
    pub(crate) align: u64,
}

/// 符号（名字已从字符串表取出；节符号的名字为空，需要时用节名）
#[derive(Debug, Clone)]
pub struct ElfSymbol {
    pub(crate) name: String,
    pub(crate) value: u64,
    pub(crate) size: u64,
    /// `STB_*`
    pub(crate) bind: u8,
    /// `STT_*`
    pub(crate) kind: u8,
    /// `st_other`（低两位是可见性）
    pub(crate) other: u8,
    /// 所在节的下标（已按 `.symtab_shndx` 展开），或 `SHN_*`
    pub(crate) shndx: u32,
}

/// 外部（docc 的镜像装载检查等）要读的文件头字段
impl ElfHeader {
    /// `e_type`（1 = REL，2 = EXEC，3 = DYN，4 = CORE）
    #[inline]
    pub fn kind(&self) -> u16 {
        self.kind
    }

    /// `e_entry`
    #[inline]
    pub fn entry(&self) -> u64 {
        self.entry
    }
}

/// 外部要读的程序头字段
impl ElfSegment {
    /// `p_type`
    #[inline]
    pub fn kind(&self) -> u32 {
        self.kind
    }

    /// `p_vaddr`
    #[inline]
    pub fn vaddr(&self) -> u64 {
        self.vaddr
    }

    /// `p_paddr`
    #[inline]
    pub fn paddr(&self) -> u64 {
        self.paddr
    }
}

/// 外部要读的节头字段
impl ElfSection {
    #[inline]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// `sh_type`
    #[inline]
    pub fn kind(&self) -> u32 {
        self.kind
    }

    /// `sh_flags`
    #[inline]
    pub fn flags(&self) -> u64 {
        self.flags
    }

    /// `sh_addr`
    #[inline]
    pub fn addr(&self) -> u64 {
        self.addr
    }

    /// `sh_size`
    #[inline]
    pub fn size(&self) -> u64 {
        self.size
    }

    /// `sh_offset`
    #[inline]
    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// `sh_addralign`，原样（可能为 0）
    #[inline]
    pub fn align(&self) -> u64 {
        self.align
    }
}

impl ElfSymbol {
    /// 符号名
    #[inline]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// `st_value`
    #[inline]
    pub fn value(&self) -> u64 {
        self.value
    }

    /// `st_size`
    #[inline]
    pub fn size(&self) -> u64 {
        self.size
    }

    /// `STT_*`
    #[inline]
    pub fn kind(&self) -> u8 {
        self.kind
    }

    /// 在本文件里有定义
    pub fn defined(&self) -> bool {
        self.shndx != SHN_UNDEF
    }
}

/// 一条重定位；`addend` 为 `None` 时是 REL（addend 在节内容里）
#[derive(Debug, Clone, Copy)]
pub struct ElfRel {
    pub(crate) offset: u64,
    pub(crate) r_type: u32,
    pub(crate) sym: u32,
    pub(crate) addend: Option<i64>,
}

/// 一个 ELF 文件
#[derive(Debug)]
pub struct ElfFile {
    name: String,
    data: Vec<u8>,
    header: ElfHeader,
    sections: Vec<ElfSection>,
    segments: Vec<ElfSegment>,
    /// 第一张 `SHT_SYMTAB`
    symbols: Vec<ElfSymbol>,
    /// COMDAT 节组：（签名, 成员节）
    groups: Vec<(String, Vec<usize>)>,
}

/// 按字节序读的游标
#[derive(Clone, Copy)]
struct Rd<'d> {
    d: &'d [u8],
    be: bool,
}

impl Rd<'_> {
    fn n(self, at: u64, n: usize) -> Result<u64, TargetError> {
        let at = usize::try_from(at).map_err(|_| TargetError::new("ELF 偏移越界"))?;
        let b = at.checked_add(n).and_then(|end| self.d.get(at..end)).ok_or_else(|| TargetError::new("ELF 文件被截断"))?;
        Ok(if self.be { b.iter().fold(0u64, |v, &x| v << 8 | u64::from(x)) } else { b.iter().rev().fold(0u64, |v, &x| v << 8 | u64::from(x)) })
    }
}

fn cstr(d: &[u8], at: u64) -> Result<String, TargetError> {
    let tail = usize::try_from(at).ok().and_then(|at| d.get(at..)).ok_or_else(|| TargetError::new("ELF 字符串表越界"))?;
    let end = tail.iter().position(|&b| b == 0).ok_or_else(|| TargetError::new("ELF 字符串没有结尾"))?;
    Ok(String::from_utf8_lossy(&tail[..end]).into_owned())
}

impl ElfFile {
    /// 解析任意 ELF 文件；`name` 只用于报错
    pub fn parse(name: impl Into<String>, data: Vec<u8>) -> Result<Self, TargetError> {
        let name = name.into();
        let err = |why: &str| TargetError::new(format!("{name}：{why}"));
        if data.get(..4) != Some(b"\x7FELF") || data.len() < 16 {
            return Err(err("不是 ELF 文件"));
        }
        let class64 = match data[4] {
            1 => false,
            2 => true,
            c => return Err(err(&format!("未知的 EI_CLASS {c}"))),
        };
        let big_endian = match data[5] {
            1 => false,
            2 => true,
            c => return Err(err(&format!("未知的 EI_DATA {c}"))),
        };
        let r = Rd { d: &data, be: big_endian };
        let w: u64 = if class64 { 8 } else { 4 };
        let wn = w as usize;
        let mut ident = [0; 16];
        ident.copy_from_slice(&data[..16]);
        let at = 24 + 3 * w;
        let mut header = ElfHeader {
            ident,
            class64,
            big_endian,
            kind: r.n(16, 2)? as u16,
            machine: r.n(18, 2)? as u16,
            version: r.n(20, 4)? as u32,
            entry: r.n(24, wn)?,
            phoff: r.n(24 + w, wn)?,
            shoff: r.n(24 + 2 * w, wn)?,
            flags: r.n(at, 4)? as u32,
            ehsize: r.n(at + 4, 2)? as u16,
            phentsize: r.n(at + 6, 2)? as u16,
            shentsize: r.n(at + 10, 2)? as u16,
            shstrndx: r.n(at + 14, 2)? as u32,
        };
        let mut phnum = r.n(at + 8, 2)?;
        let mut shnum = r.n(at + 12, 2)?;

        // 节头：（名字偏移, 节）
        let section_at = |b: u64| -> Result<(u64, ElfSection), TargetError> {
            let f = |k: u64| r.n(b + 8 + k * w, wn);
            let after = b + 8 + 4 * w;
            Ok((
                r.n(b, 4)?,
                ElfSection {
                    name: String::new(),
                    kind: r.n(b + 4, 4)? as u32,
                    flags: f(0)?,
                    addr: f(1)?,
                    offset: f(2)?,
                    size: f(3)?,
                    link: r.n(after, 4)? as u32,
                    info: r.n(after + 4, 4)? as u32,
                    align: r.n(after + 8, wn)?,
                    entsize: r.n(after + 8 + w, wn)?,
                },
            ))
        };
        // 节数、节名表下标、段数放不下时存在 0 号节头里
        if header.shoff != 0 {
            let (_, s0) = section_at(header.shoff)?;
            if shnum == 0 {
                shnum = s0.size;
            }
            if header.shstrndx == SHN_XINDEX {
                header.shstrndx = s0.link;
            }
            if phnum == 0xFFFF {
                phnum = u64::from(s0.info);
            }
        }
        let mut raw = Vec::new();
        for i in 0..if header.shoff == 0 { 0 } else { shnum } {
            raw.push(section_at(header.shoff + i * u64::from(header.shentsize))?);
        }
        let shstr = raw.get(header.shstrndx as usize).map(|(_, s)| s.offset);
        let mut sections = Vec::with_capacity(raw.len());
        for (name_off, mut s) in raw {
            if let Some(base) = shstr {
                s.name = cstr(&data, base + name_off).map_err(|e| err(&format!("{e}")))?;
            }
            sections.push(s);
        }

        let mut segments = Vec::new();
        for i in 0..phnum {
            let b = header.phoff + i * u64::from(header.phentsize);
            segments.push(if class64 {
                ElfSegment {
                    kind: r.n(b, 4)? as u32,
                    flags: r.n(b + 4, 4)? as u32,
                    offset: r.n(b + 8, 8)?,
                    vaddr: r.n(b + 16, 8)?,
                    paddr: r.n(b + 24, 8)?,
                    filesz: r.n(b + 32, 8)?,
                    memsz: r.n(b + 40, 8)?,
                    align: r.n(b + 48, 8)?,
                }
            } else {
                ElfSegment {
                    kind: r.n(b, 4)? as u32,
                    offset: r.n(b + 4, 4)?,
                    vaddr: r.n(b + 8, 4)?,
                    paddr: r.n(b + 12, 4)?,
                    filesz: r.n(b + 16, 4)?,
                    memsz: r.n(b + 20, 4)?,
                    flags: r.n(b + 24, 4)? as u32,
                    align: r.n(b + 28, 4)?,
                }
            });
        }

        let mut f = Self { name, data, header, sections, segments, symbols: Vec::new(), groups: Vec::new() };
        if let Some(st) = f.sections.iter().position(|s| s.kind == SHT_SYMTAB) {
            f.symbols = f.symbol_table(st)?;
        }
        let mut groups = Vec::new();
        for s in f.sections.iter().filter(|s| s.kind == SHT_GROUP) {
            let words: Vec<u64> = (0..s.size / 4).map(|k| r_at(&f, s.offset + 4 * k, 4)).collect::<Result<_, _>>()?;
            if words.first().is_some_and(|w| w & GRP_COMDAT != 0) {
                let sig = f.symbols.get(s.info as usize).ok_or_else(|| TargetError::new(format!("{}：节组的签名符号越界", f.name)))?;
                groups.push((f.symbol_name(sig), words[1..].iter().map(|&w| w as usize).collect()));
            }
        }
        f.groups = groups;
        Ok(f)
    }

    /// 解析时给的名字
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn header(&self) -> &ElfHeader {
        &self.header
    }

    pub fn sections(&self) -> &[ElfSection] {
        &self.sections
    }

    pub fn segments(&self) -> &[ElfSegment] {
        &self.segments
    }

    /// 第一张 `SHT_SYMTAB` 的符号（没有时为空）
    pub fn symbols(&self) -> &[ElfSymbol] {
        &self.symbols
    }

    /// COMDAT 节组：（签名, 成员节的下标）
    pub fn groups(&self) -> &[(String, Vec<usize>)] {
        &self.groups
    }

    /// 文件里 `offset` 起 `len` 字节；越界为 `None`
    pub fn raw(&self, offset: u64, len: u64) -> Option<&[u8]> {
        let start = usize::try_from(offset).ok()?;
        self.data.get(start..start.checked_add(usize::try_from(len).ok()?)?)
    }

    /// 第 `s` 节的内容（`NOBITS` 或越界为空）
    pub fn bytes(&self, s: usize) -> &[u8] {
        match self.sections.get(s) {
            Some(x) if x.kind != SHT_NOBITS => self.raw(x.offset, x.size).unwrap_or(&[]),
            _ => &[],
        }
    }

    /// 符号的显示名：没有名字的节符号用节名
    pub fn symbol_name(&self, s: &ElfSymbol) -> String {
        if s.kind == STT_SECTION && s.name.is_empty() {
            return self.sections.get(s.shndx as usize).map_or_else(String::new, |x| x.name.clone());
        }
        s.name.clone()
    }

    /// 第 `table` 节（`SHT_SYMTAB` / `SHT_DYNSYM`）里的全部符号
    pub fn symbol_table(&self, table: usize) -> Result<Vec<ElfSymbol>, TargetError> {
        let st = self.sections.get(table).ok_or_else(|| TargetError::new(format!("{}：没有第 {table} 节", self.name)))?;
        let strtab = self.sections.get(st.link as usize).ok_or_else(|| TargetError::new(format!("{}：符号表没有字符串表", self.name)))?.offset;
        let c64 = self.header.class64;
        let ent = if st.entsize != 0 { st.entsize } else if c64 { 24 } else { 16 };
        let r = |at, n| r_at(self, at, n);
        // 放不下的节下标在另一节里，每个符号 4 字节
        let extended = self.sections.iter().find(|s| s.kind == SHT_SYMTAB_SHNDX && s.link as usize == table).map(|s| s.offset);
        let mut out = Vec::with_capacity((st.size / ent) as usize);
        for i in 0..st.size / ent {
            let b = st.offset + i * ent;
            let (name, value, size, info, other, shndx) = if c64 {
                (r(b, 4)?, r(b + 8, 8)?, r(b + 16, 8)?, r(b + 4, 1)?, r(b + 5, 1)?, r(b + 6, 2)?)
            } else {
                (r(b, 4)?, r(b + 4, 4)?, r(b + 8, 4)?, r(b + 12, 1)?, r(b + 13, 1)?, r(b + 14, 2)?)
            };
            let shndx = match (shndx as u32, extended) {
                (SHN_XINDEX, Some(at)) => r(at + 4 * i, 4)? as u32,
                (n @ SHN_LORESERVE.., _) => RESERVED | n,
                (n, _) => n,
            };
            out.push(ElfSymbol {
                name: cstr(&self.data, strtab + name).map_err(|e| TargetError::new(format!("{}：{e}", self.name)))?,
                value,
                size,
                bind: (info >> 4) as u8,
                kind: (info & 0xF) as u8,
                other: other as u8,
                shndx,
            });
        }
        Ok(out)
    }

    /// 第 `rel` 节（`SHT_REL` / `SHT_RELA`）里的全部重定位
    pub fn rel_table(&self, rel: usize) -> Result<Vec<ElfRel>, TargetError> {
        let s = self.sections.get(rel).ok_or_else(|| TargetError::new(format!("{}：没有第 {rel} 节", self.name)))?;
        let rela = s.kind == SHT_RELA;
        let c64 = self.header.class64;
        let w: u64 = if c64 { 8 } else { 4 };
        let ent = if s.entsize != 0 { s.entsize } else { w * if rela { 3 } else { 2 } };
        let r = |at, n| r_at(self, at, n);
        let mut out = Vec::with_capacity((s.size / ent) as usize);
        for k in 0..s.size / ent {
            let b = s.offset + k * ent;
            let offset = r(b, w as usize)?;
            let info = r(b + w, w as usize)?;
            let (sym, r_type) = if c64 { ((info >> 32) as u32, info as u32) } else { ((info >> 8) as u32, (info & 0xFF) as u32) };
            let addend = if rela {
                let a = r(b + 2 * w, w as usize)?;
                Some(if c64 { a as i64 } else { i64::from(a as u32 as i32) })
            } else {
                None
            };
            out.push(ElfRel { offset, r_type, sym, addend });
        }
        Ok(out)
    }

    /// 作用于第 `target` 节的全部重定位（可能来自多个重定位节）
    pub fn relocs(&self, target: usize) -> Result<Vec<ElfRel>, TargetError> {
        let mut out = Vec::new();
        for (i, s) in self.sections.iter().enumerate() {
            if matches!(s.kind, SHT_RELA | SHT_REL) && s.info as usize == target {
                out.extend(self.rel_table(i)?);
            }
        }
        Ok(out)
    }
}

/// 按文件的字节序读 `n` 字节
fn r_at(f: &ElfFile, at: u64, n: usize) -> Result<u64, TargetError> {
    Rd { d: &f.data, be: f.header.big_endian }.n(at, n).map_err(|e| TargetError::new(format!("{}：{e}", f.name)))
}
