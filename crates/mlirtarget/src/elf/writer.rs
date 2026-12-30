//! 把 [`Object`] 写成 ELF 可重定位目标文件（`ET_REL`）。
//!
//! 文件布局：文件头（先写占位）→ 各节内容 → 重定位节 → `.symtab` → `.strtab` → `.shstrtab` → 节头表；
//! 最后回头改写文件头（输出端要能 `Seek`，SPEC 8.1）。
//!
//! [`ElfWriter::write_module`] 流式写出：`.text` 紧跟文件头，函数并行编码、按顺序编好一个写一个，不在内存里攒整节；
//! 其余（数据节、重定位、符号表、节头表）照常写在后面。REL 格式要写进 `.text` 的 addend 回头 seek 去改。
//!
//! 节头顺序：空节、COMDAT 节组（`.group`，须在成员之前）、`Object` 的各节、各节的重定位节、`.note.GNU-stack`、`.symtab`、`.strtab`、`.shstrtab`。
//! 节组成员（连同它们的重定位节）带 `SHF_GROUP`。
//! 符号顺序：空符号、为 `RelocTarget::Here` 生成的标签、映射符号（`ElfArch::mapping_symbol`）、局部符号、全局 / 弱符号；`.symtab` 的 `sh_info`
//! 是第一个非局部符号的下标。
//!
//! 节多到 16 位放不下时（gABI 的扩展编号，同 LLVM `ELFObjectWriter`）：节数、节名表下标存进 0 号节头，符号的节下标存进
//! `.symtab_shndx`（在 `.symtab` 之后）。

use functable::Executor;
use crate::Arch;
use std::collections::HashMap;
use std::io::SeekFrom;

use super::{ElfArch, ElfReloc};
use crate::object::{Binding, Object, RelocTarget, SectionKind, SymbolId, SymbolKind};
use crate::{Module, ObjectBuilder, TargetEmitter, TargetError};

const SHT_PROGBITS: u32 = 1;
const SHT_SYMTAB: u32 = 2;
const SHT_STRTAB: u32 = 3;
const SHT_RELA: u32 = 4;
const SHT_NOBITS: u32 = 8;
const SHT_REL: u32 = 9;
const SHT_GROUP: u32 = 17;
const SHT_SYMTAB_SHNDX: u32 = 18;
/// 从这里起的节下标是保留值，16 位字段里不能直接写
const SHN_LORESERVE: usize = 0xFF00;
const SHN_XINDEX: u16 = 0xFFFF;
const GRP_COMDAT: u32 = 1;
const SHF_WRITE: u64 = 0x1;
const SHF_ALLOC: u64 = 0x2;
const SHF_TLS: u64 = 0x400;
const STT_TLS: u8 = 6;
const SHF_EXECINSTR: u64 = 0x4;
const SHF_INFO_LINK: u64 = 0x40;
const SHF_GROUP: u64 = 0x200;

/// ELF 目标文件写出器：保存一种架构
pub struct ElfWriter<A: ElfArch = Arch> {
    arch: A,
}

/// 一个节头
#[derive(Default, Clone)]
struct Header {
    name: u32,
    kind: u32,
    flags: u64,
    offset: u64,
    size: u64,
    link: u32,
    info: u32,
    align: u64,
    entsize: u64,
}

/// 按位宽、字节序编码
struct Enc {
    c64: bool,
    be: bool,
}

impl Enc {
    fn u16(&self, b: &mut Vec<u8>, v: u16) {
        b.extend_from_slice(&if self.be { v.to_be_bytes() } else { v.to_le_bytes() });
    }

    fn u32(&self, b: &mut Vec<u8>, v: u32) {
        b.extend_from_slice(&if self.be { v.to_be_bytes() } else { v.to_le_bytes() });
    }

    fn u64(&self, b: &mut Vec<u8>, v: u64) {
        b.extend_from_slice(&if self.be { v.to_be_bytes() } else { v.to_le_bytes() });
    }

    /// 地址宽度的字段
    fn word(&self, b: &mut Vec<u8>, v: u64) {
        if self.c64 { self.u64(b, v) } else { self.u32(b, v as u32) }
    }

    /// 把 `v` 的低 `size` 字节写进 `at`（REL 的隐式 addend）
    fn patch(&self, data: &mut [u8], at: usize, size: u8, v: i64) {
        let bytes = if self.be { (v as u64).to_be_bytes() } else { (v as u64).to_le_bytes() };
        let n = size as usize;
        let src = if self.be { &bytes[8 - n..] } else { &bytes[..n] };
        data[at..at + n].copy_from_slice(src);
    }
}

/// 字符串表
#[derive(Default)]
struct Strtab {
    bytes: Vec<u8>,
}

impl Strtab {
    fn new() -> Self {
        Self { bytes: vec![0] }
    }

    fn add(&mut self, s: &str) -> u32 {
        if s.is_empty() {
            return 0;
        }
        let at = self.bytes.len() as u32;
        self.bytes.extend_from_slice(s.as_bytes());
        self.bytes.push(0);
        at
    }
}

/// 一个要写进 `.symtab` 的符号
struct Sym {
    name: String,
    /// 节头下标（0 为未定义）
    shndx: u32,
    value: u64,
    size: u64,
    bind: u8,
    kind: u8,
}

impl<A: ElfArch> ElfWriter<A> {
    pub fn new(arch: A) -> Self {
        Self { arch }
    }

    pub fn arch(&self) -> &A {
        &self.arch
    }

    /// 文件头的字节数
    fn header_size(&self) -> u64 {
        if self.arch.class64() { 64 } else { 52 }
    }

    /// 把 `obj` 写成 ELF 目标文件
    pub fn write(&self, obj: &Object, out: &mut dyn TargetEmitter) -> Result<(), TargetError> {
        write_object(&self.arch, obj, out)
    }

    /// 把模块流式写成 ELF 目标文件：`exec` 并行编码各函数，编好一个就按顺序写进文件里的 `.text`（[`ElfObject`](crate::ElfObject) 用）
    pub(crate) fn write_module(&self, exec: &impl Executor, builder: &ObjectBuilder, input: Module<'_, '_>, out: &mut dyn TargetEmitter) -> Result<(), TargetError> {
        let layout = self.arch.layout();
        let eh = self.header_size();
        let start = eh.next_multiple_of(layout.code_align.max(1));
        out.write_all(&vec![0u8; start as usize])?;
        let mut pos = start;
        let fill = layout.code_fill;
        let obj = builder.stream(exec, input, &layout, start, |pad, bytes| {
            out.write_all(&vec![fill; pad as usize])?;
            out.write_all(bytes)?;
            pos += pad + bytes.len() as u64;
            Ok(())
        })?;
        finish(&self.arch, &obj, out, pos)
    }
}

/// 按架构 `a` 把 `obj` 写成 ELF 目标文件（链接器把 [`Object`] 转成输入时也用）
pub(crate) fn write_object(a: &impl ElfArch, obj: &Object, out: &mut dyn TargetEmitter) -> Result<(), TargetError> {
    let eh = if a.class64() { 64 } else { 52 };
    out.write_all(&vec![0u8; eh as usize])?;
    finish(a, obj, out, eh)
}

/// 文件头占位（与流式写出的节）已写到 `pos`：写其余部分，最后回头改写文件头
fn finish(a: &impl ElfArch, obj: &Object, out: &mut dyn TargetEmitter, mut pos: u64) -> Result<(), TargetError> {
    {
        let enc = Enc { c64: a.class64(), be: a.big_endian() };
        let (word, eh) = if enc.c64 { (8u64, 64u64) } else { (4, 52) };

        // ---- 各节的 ELF 重定位，顺带收集要生成的局部标签 ----
        let mut labels: Vec<(usize, u64)> = Vec::new();
        // 标签 → 在 `labels` 里的下标
        let mut label_at: HashMap<(usize, u64), usize> = HashMap::new();
        let mut relocs: Vec<Vec<(ElfReloc, RelocTarget)>> = Vec::with_capacity(obj.sections.len());
        for s in &obj.sections {
            let mut rs = Vec::new();
            for r in &s.relocs {
                if let RelocTarget::Here(sec, off) = r.target {
                    let key = (sec.index(), off);
                    label_at.entry(key).or_insert_with(|| {
                        labels.push(key);
                        labels.len() - 1
                    });
                }
                for e in a.relocs(r)? {
                    rs.push((e, r.target));
                }
            }
            relocs.push(rs);
        }

        // ---- 节头下标 ----
        let n = obj.sections.len();
        let groups = obj.comdats.len();
        let shndx_of = |i: usize| (1 + groups + i) as u32;
        let with_relocs: Vec<usize> = (0..n).filter(|&i| !relocs[i].is_empty()).collect();
        // 第 i 节的重定位节的节头下标
        let mut rel_shndx = vec![None; n];
        for (k, &i) in with_relocs.iter().enumerate() {
            rel_shndx[i] = Some((1 + groups + n + k) as u32);
        }
        let mut grouped = vec![false; n];
        for (_, members) in &obj.comdats {
            for m in members {
                grouped[m.index()] = true;
            }
        }
        let note_idx = 1 + groups + n + with_relocs.len();
        let symtab_idx = note_idx + 1;

        // ---- 符号：局部在前 ----
        let mut syms = vec![Sym {
            name: String::new(),
            shndx: 0,
            value: 0,
            size: 0,
            bind: 0,
            kind: 0,
        }];
        let mut label_index = Vec::with_capacity(labels.len());
        for (k, &(sec, off)) in labels.iter().enumerate() {
            label_index.push(syms.len());
            syms.push(Sym {
                name: alloc::format!(".Ltmp{k}"),
                shndx: shndx_of(sec),
                value: off,
                size: 0,
                bind: 0,
                kind: 0,
            });
        }
        // 映射符号：每个非空的节起点一个（局部、无类型）
        for (i, sec) in obj.sections.iter().enumerate() {
            let size = if matches!(sec.kind, SectionKind::Bss | SectionKind::Tbss) || sec.streamed.is_some() { sec.size } else { sec.data.len() as u64 };
            if size == 0 {
                continue;
            }
            if let Some(name) = a.mapping_symbol(sec.kind) {
                syms.push(Sym { name, shndx: shndx_of(i), value: 0, size: 0, bind: 0, kind: 0 });
            }
        }
        let mut symbol_index = vec![0usize; obj.symbols.len()];
        for pass_local in [true, false] {
            for (i, s) in obj.symbols.iter().enumerate() {
                if (s.binding == Binding::Local) != pass_local {
                    continue;
                }
                symbol_index[i] = syms.len();
                let bind = match s.binding {
                    Binding::Local => 0,
                    Binding::Global => 1,
                    Binding::Weak => 2,
                };
                let kind = match s.kind {
                    SymbolKind::NoType => 0,
                    SymbolKind::Object => 1,
                    SymbolKind::Func => 2,
                    SymbolKind::Tls => STT_TLS,
                };
                syms.push(Sym {
                    name: s.name.clone(),
                    shndx: s.section.map_or(0, |x| shndx_of(x.index())),
                    value: s.value,
                    size: s.size,
                    bind,
                    kind,
                });
            }
        }
        // 有符号的节下标放不下：多一节 `.symtab_shndx`
        let extended = syms.iter().any(|s| s.shndx as usize >= SHN_LORESERVE);
        let strtab_idx = symtab_idx + 1 + usize::from(extended);
        let shstrtab_idx = strtab_idx + 1;
        let first_global = syms.iter().position(|s| s.bind != 0 && !s.name.is_empty()).unwrap_or(syms.len()) as u32;
        let target_index = |t: RelocTarget| match t {
            RelocTarget::Symbol(id) => symbol_index[id.index()],
            RelocTarget::Here(sec, off) => label_index[label_at[&(sec.index(), off)]],
        };

        // ---- 写 ----
        let emit = |out: &mut dyn TargetEmitter, bytes: &[u8], align: u64, pos: &mut u64| -> Result<u64, TargetError> {
            let at = pos.next_multiple_of(align.max(1));
            out.write_all(&vec![0u8; (at - *pos) as usize])?;
            out.write_all(bytes)?;
            *pos = at + bytes.len() as u64;
            Ok(at)
        };

        let mut shstr = Strtab::new();
        let mut headers = vec![Header::default()];

        // COMDAT 节组：GRP_COMDAT，再是成员（及其重定位节）的节头下标；sh_info 是签名符号
        for (sig, members) in &obj.comdats {
            let id = obj.find(sig).map(SymbolId::index).filter(|&i| obj.symbols[i].section.is_some()).ok_or_else(|| TargetError::new(alloc::format!("COMDAT 节组的签名 {sig} 没有定义")))?;
            let mut b = Vec::new();
            enc.u32(&mut b, GRP_COMDAT);
            for m in members {
                enc.u32(&mut b, shndx_of(m.index()));
                if let Some(r) = rel_shndx[m.index()] {
                    enc.u32(&mut b, r);
                }
            }
            let offset = emit(out, &b, 4, &mut pos)?;
            headers.push(Header {
                name: shstr.add(".group"),
                kind: SHT_GROUP,
                offset,
                size: b.len() as u64,
                link: symtab_idx as u32,
                info: symbol_index[id] as u32,
                align: 4,
                entsize: 4,
                ..Header::default()
            });
        }

        // 各节内容（REL 时把 addend 写进节内容）
        for (i, s) in obj.sections.iter().enumerate() {
            let (kind, flags) = match s.kind {
                SectionKind::Text => (SHT_PROGBITS, SHF_ALLOC | SHF_EXECINSTR),
                SectionKind::Data | SectionKind::RelRo => (SHT_PROGBITS, SHF_ALLOC | SHF_WRITE),
                SectionKind::ReadOnly => (SHT_PROGBITS, SHF_ALLOC),
                SectionKind::Bss => (SHT_NOBITS, SHF_ALLOC | SHF_WRITE),
                SectionKind::Tdata => (SHT_PROGBITS, SHF_ALLOC | SHF_WRITE | SHF_TLS),
                SectionKind::Tbss => (SHT_NOBITS, SHF_ALLOC | SHF_WRITE | SHF_TLS),
            };
            let (offset, size) = if matches!(s.kind, SectionKind::Bss | SectionKind::Tbss) {
                (pos.next_multiple_of(s.align), s.size)
            } else if let Some(at) = s.streamed {
                // 内容已在文件里；REL 的 addend 回头改
                if !a.rela() {
                    for (e, _) in &relocs[i] {
                        if e.size > 0 {
                            let mut field = vec![0u8; e.size as usize];
                            enc.patch(&mut field, 0, e.size, e.addend);
                            out.seek(SeekFrom::Start(at + e.offset))?;
                            out.write_all(&field)?;
                        }
                    }
                    out.seek(SeekFrom::Start(pos))?;
                }
                (at, s.size)
            } else if a.rela() {
                (emit(out, &s.data, s.align, &mut pos)?, s.data.len() as u64)
            } else {
                let mut data = s.data.clone();
                for (e, _) in &relocs[i] {
                    if e.size > 0 {
                        enc.patch(&mut data, e.offset as usize, e.size, e.addend);
                    }
                }
                (emit(out, &data, s.align, &mut pos)?, data.len() as u64)
            };
            headers.push(Header {
                name: shstr.add(&s.name),
                kind,
                flags: if grouped[i] { flags | SHF_GROUP } else { flags },
                offset,
                size,
                align: s.align,
                ..Header::default()
            });
        }

        // 重定位节
        let (rel_kind, rel_prefix, entsize) = if a.rela() {
            (SHT_RELA, ".rela", if enc.c64 { 24 } else { 12 })
        } else {
            (SHT_REL, ".rel", if enc.c64 { 16 } else { 8 })
        };
        for &i in &with_relocs {
            let mut b = Vec::new();
            for &(e, t) in &relocs[i] {
                let sym = if e.symbol { target_index(t) as u64 } else { 0 };
                enc.word(&mut b, e.offset);
                if enc.c64 {
                    enc.u64(&mut b, sym << 32 | u64::from(e.r_type));
                } else {
                    enc.u32(&mut b, (sym as u32) << 8 | (e.r_type & 0xFF));
                }
                if a.rela() {
                    enc.word(&mut b, e.addend as u64);
                }
            }
            let offset = emit(out, &b, word, &mut pos)?;
            let name = shstr.add(&alloc::format!("{rel_prefix}{}", obj.sections[i].name));
            headers.push(Header {
                name,
                kind: rel_kind,
                flags: if grouped[i] { SHF_INFO_LINK | SHF_GROUP } else { SHF_INFO_LINK },
                offset,
                size: b.len() as u64,
                link: symtab_idx as u32,
                info: shndx_of(i),
                align: word,
                entsize,
            });
        }

        // .note.GNU-stack：声明不需要可执行栈
        headers.push(Header {
            name: shstr.add(".note.GNU-stack"),
            kind: SHT_PROGBITS,
            offset: pos,
            align: 1,
            ..Header::default()
        });

        // .symtab / .strtab
        let mut strtab = Strtab::new();
        let mut b = Vec::new();
        for s in &syms {
            let name = strtab.add(&s.name);
            let info = s.bind << 4 | s.kind;
            let shndx = if s.shndx as usize >= SHN_LORESERVE { SHN_XINDEX } else { s.shndx as u16 };
            if enc.c64 {
                enc.u32(&mut b, name);
                b.extend_from_slice(&[info, 0]);
                enc.u16(&mut b, shndx);
                enc.u64(&mut b, s.value);
                enc.u64(&mut b, s.size);
            } else {
                enc.u32(&mut b, name);
                enc.u32(&mut b, s.value as u32);
                enc.u32(&mut b, s.size as u32);
                b.extend_from_slice(&[info, 0]);
                enc.u16(&mut b, shndx);
            }
        }
        let offset = emit(out, &b, word, &mut pos)?;
        headers.push(Header {
            name: shstr.add(".symtab"),
            kind: SHT_SYMTAB,
            offset,
            size: b.len() as u64,
            link: strtab_idx as u32,
            info: first_global,
            align: word,
            entsize: if enc.c64 { 24 } else { 16 },
            ..Header::default()
        });
        if extended {
            // 每个符号一项：放得下的是 0
            let mut b = Vec::with_capacity(4 * syms.len());
            for s in &syms {
                enc.u32(&mut b, if s.shndx as usize >= SHN_LORESERVE { s.shndx } else { 0 });
            }
            let offset = emit(out, &b, 4, &mut pos)?;
            headers.push(Header {
                name: shstr.add(".symtab_shndx"),
                kind: SHT_SYMTAB_SHNDX,
                offset,
                size: b.len() as u64,
                link: symtab_idx as u32,
                align: 4,
                entsize: 4,
                ..Header::default()
            });
        }
        let offset = emit(out, &strtab.bytes, 1, &mut pos)?;
        headers.push(Header {
            name: shstr.add(".strtab"),
            kind: SHT_STRTAB,
            offset,
            size: strtab.bytes.len() as u64,
            align: 1,
            ..Header::default()
        });
        let name = shstr.add(".shstrtab");
        let offset = emit(out, &shstr.bytes, 1, &mut pos)?;
        headers.push(Header {
            name,
            kind: SHT_STRTAB,
            offset,
            size: shstr.bytes.len() as u64,
            align: 1,
            ..Header::default()
        });
        debug_assert_eq!(headers.len(), shstrtab_idx + 1);
        // 放不下的节数、节名表下标存进 0 号节头，文件头里写 0 与 SHN_XINDEX
        let shnum = if headers.len() >= SHN_LORESERVE {
            headers[0].size = headers.len() as u64;
            0
        } else {
            headers.len() as u16
        };
        let shstrndx = if shstrtab_idx >= SHN_LORESERVE {
            headers[0].link = shstrtab_idx as u32;
            SHN_XINDEX
        } else {
            shstrtab_idx as u16
        };

        // 节头表
        let mut b = Vec::new();
        for h in &headers {
            enc.u32(&mut b, h.name);
            enc.u32(&mut b, h.kind);
            enc.word(&mut b, h.flags);
            enc.word(&mut b, 0); // sh_addr
            enc.word(&mut b, h.offset);
            enc.word(&mut b, h.size);
            enc.u32(&mut b, h.link);
            enc.u32(&mut b, h.info);
            enc.word(&mut b, h.align);
            enc.word(&mut b, h.entsize);
        }
        let shoff = emit(out, &b, word, &mut pos)?;

        // ---- 回头改写文件头 ----
        let mut h = vec![0x7F, b'E', b'L', b'F', if enc.c64 { 2 } else { 1 }, if enc.be { 2 } else { 1 }, 1, a.os_abi()];
        h.resize(16, 0);
        enc.u16(&mut h, 1); // ET_REL
        enc.u16(&mut h, a.machine());
        enc.u32(&mut h, 1); // EV_CURRENT
        enc.word(&mut h, 0); // e_entry
        enc.word(&mut h, 0); // e_phoff
        enc.word(&mut h, shoff);
        enc.u32(&mut h, a.flags());
        enc.u16(&mut h, eh as u16);
        enc.u16(&mut h, 0); // e_phentsize
        enc.u16(&mut h, 0); // e_phnum
        enc.u16(&mut h, if enc.c64 { 64 } else { 40 });
        enc.u16(&mut h, shnum);
        enc.u16(&mut h, shstrndx);
        debug_assert_eq!(h.len() as u64, eh);
        out.seek(SeekFrom::Start(0))?;
        out.write_all(&h)?;
        out.seek(SeekFrom::Start(pos))?;
        Ok(())
    }
}
