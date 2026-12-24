//! 可重定位的代码块：编译任务在普通内存里的产物

use alloc::string::String;
use alloc::vec::Vec;

use super::CodeReloc;

/// 可重定位的代码（或数据）块（数据块也用它，只是不带 `.eh_frame`）：编译任务（functable `scope` / `execute`）只在普通内存里产出它，再由持有
/// `&mut CodeCache` 的线程统一装入（SPEC 8.5.2 无锁并行装入）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CodeBlock {
    pub(crate) bytes: Vec<u8>,
    /// 对齐（2 的幂；取 `Layout::code_align`，数据取各对象的最大对齐）
    pub(crate) align: u64,
    /// 对外的符号与块内偏移：代码块里是函数（各有入口槽），数据块里是数据对象
    pub(crate) symbols: Vec<(String, u64)>,
    /// 只在块内用的名字（局部标签、RISC-V `%pcrel_lo` 指向的 `auipc` 等），不进缓存的符号表
    pub(crate) locals: Vec<(String, u64)>,
    pub(crate) relocs: Vec<CodeReloc>,
    /// 代码块的 `.eh_frame`（空为没有）
    pub(crate) eh_frame: Vec<u8>,
    /// `.eh_frame` 里的重定位（偏移相对 `.eh_frame`，符号按本块解析）
    pub(crate) eh_relocs: Vec<CodeReloc>,
}

impl CodeBlock {
    /// 内容为 `bytes`、按 `align`（2 的幂）对齐的一块
    pub fn new(bytes: Vec<u8>, align: u64) -> Self {
        Self { bytes, align, ..Self::default() }
    }

    /// 块内 `offset` 处是对外的符号 `name`（代码块里是函数，数据块里是数据对象）
    pub fn symbol(mut self, name: impl Into<String>, offset: u64) -> Self {
        self.symbols.push((name.into(), offset));
        self
    }

    /// 块内 `offset` 处是只在本块里用的名字 `name`
    pub fn local(mut self, name: impl Into<String>, offset: u64) -> Self {
        self.locals.push((name.into(), offset));
        self
    }

    /// 加一条重定位
    pub fn reloc(mut self, r: CodeReloc) -> Self {
        self.relocs.push(r);
        self
    }

    /// 代码块的 `.eh_frame` 与其中的重定位：放进数据区，装好后经 [`CodeCache::eh_frame`](crate::CodeCache::eh_frame) 取地址交给
    /// `__register_frame`；释放时 [`Freed::eh_frame`](crate::Freed::eh_frame) 给出它供注销
    pub fn eh_frame(mut self, bytes: Vec<u8>, relocs: Vec<CodeReloc>) -> Self {
        self.eh_frame = bytes;
        self.eh_relocs = relocs;
        self
    }
}
