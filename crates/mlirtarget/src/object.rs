//! 与文件格式无关的目标文件模型：节、符号、重定位。
//!
//! 重定位用 fixup 的**名字**描述（方言给出，如 aarch64 的 `call26`、x86 的 `rel32`），
//! 由具体格式（ELF 的 [`ElfArch`](crate::ElfArch) 等）映射成自己的重定位类型。

use mlirformat::FixupKind;
use mlirformat::Linkage;

/// 节的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    /// 代码（可执行）
    Text,
    /// 可写数据
    Data,
    /// 只读数据
    ReadOnly,
    /// 装载时要填地址、之后只读的数据（`.data.rel.ro`）：文件里标可写，由装载器在重定位之后改成只读（`PT_GNU_RELRO`）
    RelRo,
    /// 零初始化数据（文件里不占字节）
    Bss,
    /// 线程局部的有初值数据（`.tdata`）
    Tdata,
    /// 线程局部的零初始化数据（`.tbss`）
    Tbss,
}

/// 目标机器的数据布局与代码排布：编码全局数据、排列函数时用。由具体格式的架构给出（[`ElfArch::layout`](crate::ElfArch::layout)）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// 指针（与 `index`）的字节数
    pub(crate) ptr_bytes: u8,
    pub(crate) big_endian: bool,
    /// 函数在代码节里的对齐
    pub(crate) code_align: u64,
    /// 代码对齐时的填充字节
    pub(crate) code_fill: u8,
    /// 最内层环头对齐到的字节数（0 不对齐）与最多填的字节数（0 不限），同 LLVM 的 PrefLoopAlignment / MaxBytesForLoopAlignment
    pub(crate) loop_align: u64,
    pub(crate) loop_max_pad: u64,
    /// 调用帧信息（`.eh_frame` 的 CIE）；`None` 为这个目标不出展开信息
    pub(crate) unwind: Option<CallFrame>,
}

/// 目标的 DWARF 调用帧约定：`.eh_frame` 里 CIE 的参数与初始规则（进入函数时的 CFA）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallFrame {
    /// 代码对齐因子（指令长度的公约数：aarch64 为 4）
    pub(crate) code_align: u8,
    /// 数据对齐因子（保存寄存器的偏移按它缩放：64 位为 -8）
    pub(crate) data_align: i8,
    /// 返回地址所在的 DWARF 寄存器列
    pub(crate) ra_column: u8,
    /// 进入时 CFA = 寄存器 `cfa_reg` + `cfa_offset`
    pub(crate) cfa_reg: u8,
    pub(crate) cfa_offset: u8,
    /// 进入时返回地址存在 CFA + 这个偏移处（x86 的 `call` 压在栈上）；`None` 为在 `ra_column` 寄存器里
    pub(crate) ra_saved: Option<i8>,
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

impl Binding {
    /// 按链接属性定绑定：private / internal 局部，linkonce / weak / extern_weak / common 弱，其余全局
    #[inline]
    pub fn of(linkage: Linkage) -> Self {
        if linkage.is_local() {
            Binding::Local
        } else if linkage.is_weak() {
            Binding::Weak
        } else {
            Binding::Global
        }
    }
}

/// 符号的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolKind {
    NoType,
    Func,
    Object,
    /// 线程局部量（`STT_TLS`）
    Tls,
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
    pub(crate) insn: u64,
    /// 所在指令的字节数
    pub(crate) len: u32,
    /// 地址字段在指令内的字节偏移
    pub(crate) at: u32,
    /// fixup 种类（方言给出；数据重定位用 [`FixupKind::ABS64`] 等共用种类）
    pub(crate) fixup: FixupKind,
    pub(crate) target: RelocTarget,
    pub(crate) addend: i64,
}

/// 只读：外部 crate 实现 [`ElfArch::relocs`](crate::ElfArch::relocs) 时用
impl Reloc {
    /// 所在指令在节里的字节偏移
    pub fn insn(&self) -> u64 {
        self.insn
    }

    /// 所在指令的字节数
    pub fn len(&self) -> u32 {
        self.len
    }

    /// 地址字段在指令内的字节偏移
    pub fn at(&self) -> u32 {
        self.at
    }

    /// fixup 种类
    pub fn fixup(&self) -> FixupKind {
        self.fixup
    }

    /// 目标
    pub fn target(&self) -> RelocTarget {
        self.target.clone()
    }

    /// addend
    pub fn addend(&self) -> i64 {
        self.addend
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Section {
    pub(crate) name: String,
    pub(crate) kind: SectionKind,
    pub(crate) align: u64,
    pub(crate) data: Vec<u8>,
    /// `Bss` 或流式写出的节的大小（`data` 为空）
    pub(crate) size: u64,
    /// 流式写出：内容已直接写进输出文件的这个偏移处（`data` 为空）
    pub(crate) streamed: Option<u64>,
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
    /// COMDAT 节组：（签名符号名，成员节）；链接时同签名的组只留一个
    pub(crate) comdats: Vec<(String, Vec<SectionId>)>,
    /// 名字 → 第一个同名的节 / 符号（每条符号重定位都按名字查，线性找是 O(重定位 × 符号)）
    section_names: std::collections::HashMap<String, usize>,
    symbol_names: std::collections::HashMap<String, usize>,
}

impl Object {
    pub fn new() -> Self {
        Self::default()
    }

    /// 新建一节
    pub fn add_section(&mut self, name: impl Into<String>, kind: SectionKind, align: u64) -> SectionId {
        let name = name.into();
        self.section_names.entry(name.clone()).or_insert(self.sections.len());
        self.sections.push(Section {
            name,
            kind,
            align: align.max(1),
            data: Vec::new(),
            size: 0,
            streamed: None,
            relocs: Vec::new(),
        });
        SectionId(self.sections.len() - 1)
    }

    /// 新建一个流式写出的节：内容由调用方直接写进输出文件的 `file_offset` 处，这里只记大小（[`Object::advance`]）
    pub(crate) fn add_streamed_section(&mut self, name: impl Into<String>, kind: SectionKind, align: u64, file_offset: u64) -> SectionId {
        let s = self.add_section(name, kind, align);
        self.sections[s.0].streamed = Some(file_offset);
        s
    }

    /// 流式写出的节按 `align` 对齐后再加 `len` 字节；返回新加部分的偏移（调用方负责把对齐填充与内容写进文件）
    pub(crate) fn advance(&mut self, s: SectionId, len: u64, align: u64) -> u64 {
        let sec = &mut self.sections[s.0];
        debug_assert!(sec.streamed.is_some(), "只用于流式写出的节");
        let at = sec.size.next_multiple_of(align.max(1));
        sec.size = at + len;
        at
    }

    /// 登记一个 COMDAT 节组：签名是符号 `signature`（写出前须已定义），成员是节 `members`
    pub fn add_comdat(&mut self, signature: &str, members: Vec<SectionId>) {
        self.comdats.push((signature.into(), members));
    }

    /// 名为 `name` 的节
    pub fn section(&self, name: &str) -> Option<SectionId> {
        self.section_names.get(name).copied().map(SectionId)
    }

    /// 先按 `align` 用 `fill` 补齐，再追加 `bytes`；返回 `bytes` 在节里的偏移
    pub fn append(&mut self, s: SectionId, bytes: &[u8], align: u64, fill: u8) -> u64 {
        let sec = &mut self.sections[s.0];
        assert!(sec.streamed.is_none(), "流式写出的节不能 append");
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
        if matches!(sec.kind, SectionKind::Bss | SectionKind::Tbss) || sec.streamed.is_some() { sec.size } else { sec.data.len() as u64 }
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
                self.symbol_names.insert(name.into(), self.symbols.len());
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
        self.symbol_names.insert(name.into(), self.symbols.len());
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

    /// 外部（未定义）符号 `id` 是线程局部量：引用它的目标文件里也要标成 `STT_TLS`，否则链接器报 TLS 与非 TLS 不符
    pub(crate) fn mark_tls(&mut self, id: SymbolId) {
        let s = &mut self.symbols[id.0];
        if s.section.is_none() {
            s.kind = SymbolKind::Tls;
        }
    }

    /// 把 `name` 定义成已定义的符号 `target` 的别名（同一节、同一位置、同样大小与种类）；`target` 还没定义为 `false`
    pub(crate) fn alias(&mut self, name: &str, target: &str, binding: Binding) -> bool {
        let Some(t) = self.find(target).map(|id| self.symbols[id.0].clone()) else { return false };
        let Some(s) = t.section else { return false };
        self.define(name, s, t.value, t.size, binding, t.kind);
        true
    }

    /// 名为 `name` 的符号（按名哈希查）
    pub(crate) fn find(&self, name: &str) -> Option<SymbolId> {
        self.symbol_names.get(name).copied().map(SymbolId)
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
