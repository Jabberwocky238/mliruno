//! one-shot-bufferize 的选项（上游 `OneShotBufferizationOptions` 中用到的部分）。

use alloc::string::String;
use alloc::vec::Vec;

/// 不知道布局时缓冲区类型取哪种布局（上游 `LayoutMapOption`）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LayoutMap {
    /// 偏移、步长全动态：`strided<[?, ..], offset: ?>`
    #[default]
    FullyDynamic,
    /// 恒等布局
    Identity,
    /// 按函数体推断（只用于函数边界）
    Infer,
}

/// 默认内存空间怎样定（上游 `defaultMemorySpaceFn`）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MemorySpace {
    /// 不写内存空间
    #[default]
    Default,
    /// 推不出就报错（`must-infer-memory-space`）
    MustInfer,
    /// 取张量的 encoding（`use-encoding-for-memory-space`）
    Encoding,
}

/// one-shot-bufferize 的选项
#[derive(Debug, Clone)]
pub struct BufferizeOptions {
    /// 不分析，每次写都先拷贝（`copy-before-write`）
    pub copy_before_write: bool,
    /// 只缓冲化这些方言的 op（`dialect-filter`；空为全部）
    pub dialect_filter: Vec<String>,
    /// 缓冲化函数边界（`bufferize-function-boundaries`）
    pub function_boundaries: bool,
    /// 不知道布局的张量（`unknown-type-conversion`）
    pub unknown_layout: LayoutMap,
    /// 函数边界的张量（`function-boundary-type-conversion`）
    pub function_layout: LayoutMap,
    /// 默认内存空间
    pub memory_space: MemorySpace,
    /// 允许不认识的 op（`allow-unknown-ops`）
    pub allow_unknown_ops: bool,
    /// 允许循环返回新分配的缓冲区（`allow-return-allocs-from-loops`）
    pub allow_return_allocs_from_loops: bool,
    /// 新分配缓冲区的对齐（`buffer-alignment`；0 为不写）
    pub alignment: u64,
}

impl Default for BufferizeOptions {
    fn default() -> Self {
        Self {
            copy_before_write: false,
            dialect_filter: Vec::new(),
            function_boundaries: false,
            unknown_layout: LayoutMap::FullyDynamic,
            function_layout: LayoutMap::Infer,
            memory_space: MemorySpace::Default,
            allow_unknown_ops: false,
            allow_return_allocs_from_loops: false,
            alignment: 64,
        }
    }
}
