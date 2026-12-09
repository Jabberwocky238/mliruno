//! 可重定位的代码块：编译任务在普通内存里的产物

use alloc::string::String;
use alloc::vec::Vec;

use super::CodeReloc;

/// 可重定位的代码（或数据）块（数据块也用它，只是不带 `.eh_frame`）：编译任务（moremath `split`）只在普通内存里产出它，再由持有 `&mut CodeCache` 的线程
/// 统一装入（SPEC 8.5.2 无锁并行装入）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CodeBlock {
    pub bytes: Vec<u8>,
    /// 对齐（2 的幂；取 `Layout::code_align`，数据取各对象的最大对齐）
    pub align: u64,
    /// 对外的符号与块内偏移：代码块里是函数（各有入口槽），数据块里是数据对象
    pub symbols: Vec<(String, u64)>,
    /// 只在块内用的名字（局部标签、RISC-V `%pcrel_lo` 指向的 `auipc` 等），不进缓存的符号表
    pub locals: Vec<(String, u64)>,
    pub relocs: Vec<CodeReloc>,
    /// 代码块的 `.eh_frame`（空为没有）：放进数据区，装好后经 [`CodeCache::eh_frame`](crate::CodeCache::eh_frame) 取地址交给
    /// `__register_frame`；释放时 [`Freed::eh_frame`](crate::Freed::eh_frame) 给出它供注销
    pub eh_frame: Vec<u8>,
    /// `.eh_frame` 里的重定位（偏移相对 `.eh_frame`，符号按本块解析）
    pub eh_relocs: Vec<CodeReloc>,
}
