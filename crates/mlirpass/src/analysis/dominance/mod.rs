//! 支配关系：
//! - [`RegionDom`]：一个 region 的块图与支配树，按序号查；
//! - [`BlockDominance`]：跨嵌套 region 的块 / op 支配；
//! - [`Frontiers`]：支配边界；
//! - [`DfsDom`]：子节点按 LLVM 编号排列的支配树。

mod block;
mod dfs;
mod frontier;
mod region;

pub(crate) use block::BlockDominance;
pub(crate) use dfs::DfsDom;
pub(crate) use frontier::Frontiers;
pub(crate) use region::RegionDom;
