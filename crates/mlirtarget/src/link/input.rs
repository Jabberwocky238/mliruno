//! 链接器的输入：ELF 可重定位目标文件（小端，32 / 64 位）与 GNU ar 静态库

use crate::TargetError;

pub(super) const SHT_SYMTAB: u32 = 2;
pub(super) const SHT_RELA: u32 = 4;
pub(super) const SHT_NOBITS: u32 = 8;
pub(super) const SHT_REL: u32 = 9;
pub(super) const SHT_GROUP: u32 = 17;
const GRP_COMDAT: u64 = 1;
pub(super) const SHF_ALLOC: u64 = 0x2;
pub(super) const SHF_TLS: u64 = 0x400;
pub(super) const SHN_UNDEF: u16 = 0;
pub(super) const SHN_ABS: u16 = 0xFFF1;
pub(super) const SHN_COMMON: u16 = 0xFFF2;
pub(super) const STB_LOCAL: u8 = 0;
pub(super) const STB_GLOBAL: u8 = 1;
pub(super) const STB_WEAK: u8 = 2;
pub(super) const STT_SECTION: u8 = 3;
pub(super) const STT_TLS: u8 = 6;

/// 输入文件里的一节
#[derive(Debug, Clone)]
pub(super) struct Section {
    pub(super) name: String,
    pub(super) kind: u32,
    pub(super) flags: u64,
    pub(super) offset: usize,
    pub(super) size: u64,
    pub(super) info: u32,
    pub(super) align: u64,
}

/// 输入文件里的一个符号
#[derive(Debug, Clone)]
pub(super) struct Sym {
    pub(super) name: String,
    pub(super) value: u64,
    pub(super) size: u64,
    pub(super) bind: u8,
    pub(super) kind: u8,
    pub(super) shndx: u16,
}

impl Sym {
    pub(super) fn defined(&self) -> bool {
        self.shndx != SHN_UNDEF
    }
}

/// 一条重定位；`addend` 为 `None` 时是 REL（addend 在节内容里）
#[derive(Debug, Clone, Copy)]
pub(super) struct Rel {
    pub(super) offset: u64,
    pub(super) r_type: u32,
    pub(super) sym: u32,
    pub(super) addend: Option<i64>,
}

/// 一个 ELF 可重定位目标文件
#[derive(Debug)]
pub(super) struct ElfFile {
    pub(super) name: String,
    data: Vec<u8>,
    c64: bool,
    pub(super) sections: Vec<Section>,
    pub(super) symbols: Vec<Sym>,
    /// COMDAT 节组：（签名, 成员节）
    pub(super) groups: Vec<(String, Vec<usize>)>,
}

fn rd(d: &[u8], at: usize, n: usize) -> Result<u64, TargetError> {
    let b = d.get(at..at + n).ok_or_else(|| TargetError::new("ELF 文件被截断"))?;
    Ok(b.iter().rev().fold(0u64, |v, &x| v << 8 | u64::from(x)))
}

fn cstr(d: &[u8], at: usize) -> Result<String, TargetError> {
    let tail = d.get(at..).ok_or_else(|| TargetError::new("ELF 字符串表越界"))?;
    let end = tail.iter().position(|&b| b == 0).ok_or_else(|| TargetError::new("ELF 字符串没有结尾"))?;
    Ok(String::from_utf8_lossy(&tail[..end]).into_owned())
}

impl ElfFile {
    /// 解析；必须是小端、`ET_REL`、机器号 `machine`、位宽 `class64`
    pub(super) fn parse(name: String, data: Vec<u8>, machine: u16, class64: bool) -> Result<Self, TargetError> {
        let err = |why: &str| TargetError::new(format!("{name}：{why}"));
        if data.get(..4) != Some(b"\x7FELF") {
            return Err(err("不是 ELF 文件"));
        }
        let c64 = data[4] == 2;
        if c64 != class64 || data.get(5) != Some(&1) {
            return Err(err("位宽或字节序与目标不符（只支持小端）"));
        }
        let d = &data;
        if rd(d, 16, 2)? != 1 {
            return Err(err("不是可重定位目标文件（ET_REL）"));
        }
        if rd(d, 18, 2)? != u64::from(machine) {
            return Err(err("机器号与目标不符"));
        }
        let w = if c64 { 8 } else { 4 };
        let (shoff, shentsize_at) = if c64 { (rd(d, 0x28, 8)? as usize, 0x3A) } else { (rd(d, 0x20, 4)? as usize, 0x2E) };
        let shentsize = rd(d, shentsize_at, 2)? as usize;
        let shnum = rd(d, shentsize_at + 2, 2)? as usize;
        let shstrndx = rd(d, shentsize_at + 4, 2)? as usize;
        // （名字偏移, 类型, 标志, 偏移, 大小, link, info, 对齐, entsize）
        let mut raw = Vec::with_capacity(shnum);
        for i in 0..shnum {
            let b = shoff + i * shentsize;
            let f = |k: usize| rd(d, b + 8 + k * w, w);
            let after = b + 8 + 4 * w;
            raw.push((
                rd(d, b, 4)? as usize,
                rd(d, b + 4, 4)? as u32,
                f(0)?,
                f(2)? as usize,
                f(3)?,
                rd(d, after, 4)? as u32,
                rd(d, after + 4, 4)? as u32,
                rd(d, after + 8, w)?,
                rd(d, after + 8 + w, w)?,
            ));
        }
        let shstr = raw.get(shstrndx).ok_or_else(|| err("没有节名字符串表"))?.3;
        let mut sections = Vec::with_capacity(shnum);
        for r in &raw {
            sections.push(Section { name: cstr(d, shstr + r.0)?, kind: r.1, flags: r.2, offset: r.3, size: r.4, info: r.6, align: r.7.max(1) });
        }
        let mut symbols = Vec::new();
        if let Some(st) = raw.iter().find(|r| r.1 == SHT_SYMTAB) {
            let strtab = raw.get(st.5 as usize).ok_or_else(|| err("符号表没有字符串表"))?.3;
            let ent = if c64 { 24 } else { 16 };
            for i in 0..st.4 as usize / ent {
                let b = st.3 + i * ent;
                let (name, value, size, info, shndx) = if c64 {
                    (rd(d, b, 4)?, rd(d, b + 8, 8)?, rd(d, b + 16, 8)?, rd(d, b + 4, 1)?, rd(d, b + 6, 2)?)
                } else {
                    (rd(d, b, 4)?, rd(d, b + 4, 4)?, rd(d, b + 8, 4)?, rd(d, b + 12, 1)?, rd(d, b + 14, 2)?)
                };
                symbols.push(Sym { name: cstr(d, strtab + name as usize)?, value, size, bind: (info >> 4) as u8, kind: (info & 0xF) as u8, shndx: shndx as u16 });
            }
        }
        let mut groups = Vec::new();
        for r in raw.iter().filter(|r| r.1 == SHT_GROUP) {
            let words: Vec<u64> = (0..r.4 as usize / 4).map(|k| rd(d, r.3 + 4 * k, 4)).collect::<Result<_, _>>()?;
            if words.first().is_some_and(|f| f & GRP_COMDAT != 0) {
                let sig = symbols.get(r.6 as usize).ok_or_else(|| err("节组的签名符号越界"))?;
                // 签名是节符号时用节名
                let sig = if sig.kind == STT_SECTION { sections.get(sig.shndx as usize).map_or(String::new(), |s: &Section| s.name.clone()) } else { sig.name.clone() };
                groups.push((sig, words[1..].iter().map(|&w| w as usize).collect()));
            }
        }
        Ok(Self { name, data, c64, sections, symbols, groups })
    }

    /// 节的内容（`NOBITS` 为空）
    pub(super) fn bytes(&self, s: usize) -> &[u8] {
        let s = &self.sections[s];
        if s.kind == SHT_NOBITS { &[] } else { self.data.get(s.offset..s.offset + s.size as usize).unwrap_or(&[]) }
    }

    /// 作用于第 `target` 节的全部重定位
    pub(super) fn relocs(&self, target: usize) -> Result<Vec<Rel>, TargetError> {
        let mut out = Vec::new();
        let w = if self.c64 { 8 } else { 4 };
        for (i, s) in self.sections.iter().enumerate() {
            if !matches!(s.kind, SHT_RELA | SHT_REL) || s.info as usize != target {
                continue;
            }
            let rela = s.kind == SHT_RELA;
            let ent = w * if rela { 3 } else { 2 };
            let d = self.bytes(i);
            for k in 0..d.len() / ent {
                let b = k * ent;
                let offset = rd(d, b, w)?;
                let info = rd(d, b + w, w)?;
                let (sym, r_type) = if self.c64 { ((info >> 32) as u32, info as u32) } else { ((info >> 8) as u32, (info & 0xFF) as u32) };
                let addend = if rela {
                    let a = rd(d, b + 2 * w, w)?;
                    Some(if self.c64 { a as i64 } else { a as u32 as i32 as i64 })
                } else {
                    None
                };
                out.push(Rel { offset, r_type, sym, addend });
            }
        }
        Ok(out)
    }
}

/// GNU ar 静态库的成员：（名字, 内容）
pub(super) fn archive_members(name: &str, data: &[u8]) -> Result<Vec<(String, Vec<u8>)>, TargetError> {
    let err = |why: &str| TargetError::new(format!("{name}：{why}"));
    if data.get(..8) != Some(b"!<arch>\n") {
        return Err(err("不是 ar 静态库（thin archive 也不支持）"));
    }
    let mut at = 8;
    let mut long_names: &[u8] = &[];
    let mut out = Vec::new();
    while at + 60 <= data.len() {
        let h = &data[at..at + 60];
        if &h[58..60] != b"`\n" {
            return Err(err("坏的成员头"));
        }
        let field = |r: core::ops::Range<usize>| String::from_utf8_lossy(&h[r]).trim().to_string();
        let size: usize = field(48..58).parse().map_err(|_| err("坏的成员大小"))?;
        let body = data.get(at + 60..at + 60 + size).ok_or_else(|| err("成员被截断"))?;
        let raw = field(0..16);
        if raw == "/" || raw == "/SYM64/" {
            // 符号索引：不用，成员的符号表自己读
        } else if raw == "//" {
            long_names = body;
        } else {
            let member = if let Some(off) = raw.strip_prefix('/') {
                let off: usize = off.parse().map_err(|_| err("坏的长名字"))?;
                let tail = long_names.get(off..).ok_or_else(|| err("长名字越界"))?;
                let end = tail.iter().position(|&b| b == b'\n').unwrap_or(tail.len());
                String::from_utf8_lossy(&tail[..end]).trim_end_matches('/').to_string()
            } else {
                raw.trim_end_matches('/').to_string()
            };
            out.push((format!("{name}({member})"), body.to_vec()));
        }
        at += 60 + size + (size & 1);
    }
    Ok(out)
}
