//! 代码块里的一条重定位

use alloc::string::String;

/// 代码块里的一条重定位：填写复用 [`LinkArch::apply`](crate::LinkArch::apply)，只是地址换成内存里的真实地址
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeReloc {
    /// 块内的位置（ELF 的 `r_offset`）
    pub(crate) offset: u64,
    /// ELF 重定位类型号
    pub(crate) r_type: u32,
    /// 目标符号：块内的（[`CodeBlock::symbols`](crate::CodeBlock::symbols) / [`CodeBlock::locals`](crate::CodeBlock::locals)）、
    /// 缓存里已装的，或宿主进程里的
    pub(crate) symbol: String,
    pub(crate) addend: i64,
}
