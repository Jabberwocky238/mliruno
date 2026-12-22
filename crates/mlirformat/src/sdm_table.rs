//! x86 SDM 形式 op 的编码表：注册表、各游标 / 打印器都带着它，但只有 x86 方言会登记。
//! 没开 `dialect-x86` 时换成一个造不出来的空类型，公共部分照旧编译。

#[cfg(feature = "dialect-x86")]
pub(crate) use crate::dialects::x86::SdmTable;

#[cfg(not(feature = "dialect-x86"))]
pub(crate) use absent::SdmTable;

#[cfg(not(feature = "dialect-x86"))]
mod absent {
    use alloc::string::String;
    use alloc::vec::Vec;

    /// 造不出来（`never` 没有值）；字段同 x86 方言的编码表里注册表读的那两项
    #[derive(Debug)]
    pub(crate) struct SdmTable {
        pub(crate) mnemonics: Vec<String>,
        pub(crate) patterns: Vec<(u64, u64)>,
        #[allow(dead_code)]
        never: core::convert::Infallible,
    }
}
