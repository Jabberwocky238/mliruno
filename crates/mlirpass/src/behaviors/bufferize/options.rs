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

/// 原地分析按什么顺序看 op（上游 `AnalysisHeuristic`）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Heuristic {
    /// 后序倒过来
    #[default]
    BottomUp,
    /// 后序
    TopDown,
    /// 先从 region 终结符往上
    BottomUpFromTerminators,
    /// 打乱（种子见 `fuzzer_seed`），用于测试分析与顺序无关
    Fuzzer,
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
    /// 原地分析的顺序（`analysis-heuristic`）
    pub heuristic: Heuristic,
    /// 只分析、把结果标在 op 上（`test-analysis-only`）
    pub test_analysis_only: bool,
    /// 把各张量值的别名集合标在 op 上（`dump-alias-sets`，要求 `test-analysis-only`）
    pub dump_alias_sets: bool,
    /// 检查并行 region 间的冲突（`check-parallel-regions`）
    pub check_parallel_regions: bool,
    /// 不分析这些函数，其中每次写都先拷贝（`no-analysis-func-filter`）
    pub no_analysis_funcs: Vec<String>,
    /// `Heuristic::Fuzzer` 打乱顺序的种子（`analysis-fuzzer-seed`）
    pub fuzzer_seed: u64,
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
            heuristic: Heuristic::BottomUp,
            test_analysis_only: false,
            dump_alias_sets: false,
            check_parallel_regions: true,
            no_analysis_funcs: Vec::new(),
            fuzzer_seed: 0,
        }
    }
}
