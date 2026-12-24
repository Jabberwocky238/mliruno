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

impl CodeReloc {
    /// 块内 `offset` 处有一条 ELF 类型号为 `r_type` 的重定位，指向 `symbol + addend`
    pub fn new(offset: u64, r_type: u32, symbol: impl Into<String>, addend: i64) -> Self {
        Self { offset, r_type, symbol: symbol.into(), addend }
    }
}
