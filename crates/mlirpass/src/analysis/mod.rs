//! 分析：从 IR 算出事实、供 pass 查询的结构体。只读 IR，不改 IR。
//!
//! 依赖方向是单向的：`behaviors`（各 op 怎么做）← `analysis` ← `passes`。
//! - 按 op 不同的部分写成行为，分析只查行为表，不按 op 分支；
//! - `behaviors` 不引用这里，这里不引用 `passes`；
//! - 几个 pass 都要的事实放这里，不各算一份；只有一个 pass 用、离开它没有意义的状态留在那个 pass 里。
//!
//! | 分析 | 回答 |
//! |---|---|
//! | [`RegionDom`] | 一个 region 的块图与支配树 |
//! | [`BlockDominance`] | 跨嵌套 region 的块 / op 支配关系 |
//! | [`Cfg`]、[`Loop`] | 自然循环：循环体、回边、入口边、出口、嵌套 |
//! | [`BlockFreq`] | 各块的静态执行频率 |
//! | [`IntRanges`] | 各值的整数范围 |
//! | [`FuncAlias`]、[`uses_of`] 等 | 两处访存会不会重叠、指针的用处与逃逸 |

mod alias;
mod block_dominance;
mod block_freq;
mod int_ranges;
mod loops;
mod region_dom;

pub(crate) use alias::{AliasResult, Clobber, FuncAlias, MemLoc, PtrUse, UseKind, arg_has, clobbers, decompose, libc_args, ordered, plain_store_of, reaching, root_alloca, same_gep, underlying_objects, uses_of};
pub(crate) use block_dominance::BlockDominance;
pub(crate) use block_freq::BlockFreq;
pub use int_ranges::IntRanges;
pub(crate) use loops::{block_in, edge_operands, loops, nest, offset_from, pointer_exit, ptr_offset, Cfg, Flow, Loop};
pub(crate) use region_dom::RegionDom;
