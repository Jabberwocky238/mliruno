//! 与文件格式无关的目标文件模型：节、符号、重定位。
//!
//! 重定位用 fixup 的**名字**描述（方言给出，如 aarch64 的 `call26`、x86 的 `rel32`），
//! 由具体格式（ELF 的 [`ElfArch`](crate::ElfArch) 等）映射成自己的重定位类型。

/// 节的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    /// 代码（可执行）
    Text,
    /// 可写数据
    Data,
    /// 只读数据
    ReadOnly,
    /// 零初始化数据（文件里不占字节）
    Bss,
}

/// 目标机器的数据布局与代码排布：编码全局数据、排列函数时用。由具体格式的架构给出（[`ElfArch::layout`](crate::ElfArch::layout)）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// 指针（与 `index`）的字节数
    pub ptr_bytes: u8,
    pub big_endian: bool,
    /// 函数在代码节里的对齐
    pub code_align: u64,
    /// 代码对齐时的填充字节
    pub code_fill: u8,
}

/// 节在 [`Object`] 里的编号
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SectionId(usize);

/// 符号在 [`Object`] 里的编号
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SymbolId(usize);

/// 符号的可见范围
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Binding {
    Local,
    Global,
    Weak,
}

/// 符号的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolKind {
    NoType,
    Func,
    Object,
}

/// 重定位指向哪里
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelocTarget {
    /// 一个符号
    Symbol(SymbolId),
    /// 某节里的某个位置（如 RISC-V `pcrel_lo12` 指向它配对的 `auipc`）：写出时生成一个局部标签
    Here(SectionId, u64),
}

/// 一处重定位：指令在节里的偏移、长度、地址字段在指令内的偏移，fixup 名字，目标，addend
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reloc {
    /// 所在指令在节里的字节偏移
    pub insn: u64,
    /// 所在指令的字节数
    pub len: u32,
    /// 地址字段在指令内的字节偏移
    pub at: u32,
    /// fixup 名字（方言给出）
    pub fixup: &'static str,
    pub target: RelocTarget,
    pub addend: i64,
}

#[derive(Debug, Clone)]
pub(crate) struct Section {
    pub(crate) name: String,
    pub(crate) kind: SectionKind,
    pub(crate) align: u64,
    pub(crate) data: Vec<u8>,
    /// `Bss` 的大小（`data` 为空）
    pub(crate) size: u64,
    pub(crate) relocs: Vec<Reloc>,
}

#[derive(Debug, Clone)]
pub(crate) struct Symbol {
    pub(crate) name: String,
    /// `None` 为未定义（外部）符号
    pub(crate) section: Option<SectionId>,
    pub(crate) value: u64,
    pub(crate) size: u64,
    pub(crate) binding: Binding,
    pub(crate) kind: SymbolKind,
}

/// 目标文件：若干节与符号
#[derive(Debug, Clone, Default)]
pub struct Object {
    pub(crate) sections: Vec<Section>,
    pub(crate) symbols: Vec<Symbol>,
}

impl Object {
    pub fn new() -> Self {
        Self::default()
    }

    /// 新建一节
    pub fn add_section(&mut self, name: impl Into<String>, kind: SectionKind, align: u64) -> SectionId {
        self.sections.push(Section {
            name: name.into(),
            kind,
            align: align.max(1),
            data: Vec::new(),
            size: 0,
            relocs: Vec::new(),
        });
        SectionId(self.sections.len() - 1)
    }

    /// 名为 `name` 的节
    pub fn section(&self, name: &str) -> Option<SectionId> {
        self.sections.iter().position(|s| s.name == name).map(SectionId)
    }

    /// 先按 `align` 用 `fill` 补齐，再追加 `bytes`；返回 `bytes` 在节里的偏移
    pub fn append(&mut self, s: SectionId, bytes: &[u8], align: u64, fill: u8) -> u64 {
        let sec = &mut self.sections[s.0];
        let at = sec.data.len().next_multiple_of(align.max(1) as usize);
        sec.data.resize(at, fill);
        sec.data.extend_from_slice(bytes);
        sec.align = sec.align.max(align);
        at as u64
    }

    /// 零初始化节扩大到 `size` 字节以上，按 `align` 对齐；返回新加部分的偏移
    pub fn reserve(&mut self, s: SectionId, size: u64, align: u64) -> u64 {
        let sec = &mut self.sections[s.0];
        let at = sec.size.next_multiple_of(align.max(1));
        sec.size = at + size;
        sec.align = sec.align.max(align);
        at
    }

    /// 节 `s` 当前的字节数
    pub fn section_len(&self, s: SectionId) -> u64 {
        let sec = &self.sections[s.0];
        if sec.kind == SectionKind::Bss { sec.size } else { sec.data.len() as u64 }
    }

    /// 定义一个符号；同名的未定义符号会被就地补成定义
    pub fn define(&mut self, name: &str, s: SectionId, value: u64, size: u64, binding: Binding, kind: SymbolKind) -> SymbolId {
        let def = Symbol {
            name: name.into(),
            section: Some(s),
            value,
            size,
            binding,
            kind,
        };
        match self.find(name) {
            Some(id) => {
                self.symbols[id.0] = def;
                id
            }
            None => {
                self.symbols.push(def);
                SymbolId(self.symbols.len() - 1)
            }
        }
    }

    /// 名为 `name` 的符号；没有就登记成未定义的全局符号
    pub fn symbol(&mut self, name: &str) -> SymbolId {
        if let Some(id) = self.find(name) {
            return id;
        }
        self.symbols.push(Symbol {
            name: name.into(),
            section: None,
            value: 0,
            size: 0,
            binding: Binding::Global,
            kind: SymbolKind::NoType,
        });
        SymbolId(self.symbols.len() - 1)
    }

    fn find(&self, name: &str) -> Option<SymbolId> {
        self.symbols.iter().position(|s| s.name == name).map(SymbolId)
    }

    /// 在节 `s` 登记一处重定位
    pub fn add_reloc(&mut self, s: SectionId, r: Reloc) {
        self.sections[s.0].relocs.push(r);
    }
}

impl SectionId {
    pub(crate) fn index(self) -> usize {
        self.0
    }
}

impl SymbolId {
    pub(crate) fn index(self) -> usize {
        self.0
    }
}
