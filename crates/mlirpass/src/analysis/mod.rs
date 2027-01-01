//! 分析：从 IR 算出事实、供 pass 查询的结构体。只读 IR，不改 IR。
//!
//! 依赖方向是单向的：`behaviors`（各 op 怎么做）← `analysis` ← `passes`。
//! - 按 op 不同的部分写成行为，分析只查行为表，不按 op 分支；
//! - `behaviors` 不引用这里，这里不引用 `passes`；
//! - 从 IR 算出事实的都放这里；"打算怎么改"的计划、改写过程中的状态留在那个 pass 里。
//!
//! 结果由 [`Analyses`] 缓存、跨 pass 复用（`rw.analyses()`），按版本号判断还作不作数。
//!
//! 一个分析一个文件夹：
//!
//! | 文件夹 | 回答 |
//! |---|---|
//! | `dominance` | 支配树之外的一层：跨 region 支配、LLVM 约定的支配次序 |
//! | `loops` | 自然循环：循环体、回边、出口、嵌套；归纳变量的查询 |
//! | `loop_memory` | 循环里写了什么、读能不能提出去 |
//! | `block_order`、`block_sccs`、`reachability` | 块的后序 / 逆后序、强连通分量、走不走得到 |
//! | `block_freq` | 各块的静态执行频率 |
//! | `liveness` | 值在哪些块活着 |
//! | `live_values` | 哪些值会被有副作用的 op 用到 |
//! | `const_prop` | 哪些值是常量、哪些块走得到 |
//! | `int_ranges` | 各值的整数范围 |
//! | `induction_ranges` | 循环归纳变量的无符号范围 |
//! | `constraints` | 支配处的线性不等式能不能证出一个比较 |
//! | `call_graph` | 谁直接调谁、强连通分量 |
//! | `symbols` | 符号引用、哪些符号活着 |
//! | `capture` | 指针参数会不会被捕获 |
//! | `alias` | 两处访存会不会重叠、指针的用处与逃逸 |
//! | `buffer_alias` | memref 经视图、region 分支传到哪些值 |
//! | `slot_uses`、`slot_lifetime` | 栈槽上的读写、活着的区间 |
//! | `equivalence` | 两个 region / op 结构上是否相同 |
//! | `region_captures` | region 用到哪些外面定义的值 |
//! | `one_shot` | 张量操作数能不能原地缓冲化 |
//! | `affine_loops`、`affine_invariance` | 仿射循环的依赖与归约；循环不变 |
//! | `xegpu_layout` | xegpu 各值的分布布局 |
//! | `call_sites`、`stack_slots` | 机器层：调用的位置、是否在调用之后、按 sp 寻址的栈槽 |

mod affine_invariance;
mod analyses;
mod affine_loops;
mod alias;
mod block_freq;
mod block_order;
mod block_sccs;
mod buffer_alias;
mod call_graph;
mod call_sites;
mod capture;
mod const_eval;
mod const_prop;
mod constraints;
mod dominance;
mod equivalence;
mod induction_ranges;
mod int_ranges;
mod live_values;
mod liveness;
mod loop_memory;
mod loops;
mod one_shot;
mod reachability;
mod region_captures;
mod shared;
mod slot_lifetime;
mod slot_uses;
mod stack_slots;
mod symbols;
#[cfg(test)]
mod test_rewriters;
mod xegpu_layout;

pub(crate) use affine_invariance::AffineInvariance;
pub(crate) use affine_loops::{AffineLoops, Reduction};
pub(crate) use alias::{AliasResult, Captures, Clobber, FuncAlias, MemLoc, PtrUse, UseKind, arg_has, clobbers, decompose, libc_args, ordered, plain_store_of, reaching, root_alloca, same_gep, underlying_objects, uses_of};
pub(crate) use block_freq::BlockFreq;
pub(crate) use block_order::{post_order, rpo_order};
pub(crate) use block_sccs::BlockSccs;
pub(crate) use buffer_alias::BufferAliases;
pub(crate) use call_graph::{callable_body, callee_name, is_node, CallGraph};
pub(crate) use call_sites::{AcrossCall, AfterCall, CallFacts};
pub(crate) use capture::{symbol_ref_name, ParamCapture};
pub(crate) use const_eval::{eval_op, sext};
pub(crate) use const_prop::{ConstProp, Lat, Reach};
pub(crate) use constraints::decide_by_constraints;
pub(crate) use dominance::{llvm_dominates, llvm_subtrees};
pub(crate) use equivalence::{ops_equivalent, BlockNumbering, RegionEquivalence};
pub(crate) use induction_ranges::InductionRanges;
pub use int_ranges::{IntRangeOptions, IntRanges};
pub(crate) use live_values::{LiveValues, RegionLive};
pub(crate) use liveness::{live_through, BlockLiveness, LiveBlocks};
pub(crate) use loop_memory::LoopMemory;
pub(crate) use loops::{block_in, edge_operands, loops, natural_loops, nest, offset_from, pointer_exit, ptr_offset, Backedges, Loop};
pub(crate) use one_shot::{Failure, OneShotAnalyzer, OneShotConfig, OneShotModule};
pub(crate) use reachability::Reachable;
pub(crate) use region_captures::{region_postorder, used_values_defined_above};
pub(crate) use slot_lifetime::{slot_lifetimes, LiveSpan};
pub(crate) use slot_uses::SlotUses;
pub(crate) use stack_slots::{overlaps, Accesses, Cells, Kept, LiveBytes, Slot, SlotIds, SlotValues, Slots, SpAddrs};
pub(crate) use symbols::{attr_refs, own_refs, refs_in, SymbolLiveness};
pub(crate) use xegpu_layout::{chunk_size, fixed_vector_dims, is_layout_anchor, tile_offsets, LayoutOps, LayoutSnapshot, XeGpuLayouts};

pub use shared::{PassRewriter, Shared};
