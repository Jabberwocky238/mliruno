//! 分析结果的缓存 [`Analyses`]：每个借出的子 IR（通常是一个函数）一份，在它上面依次跑的 pass 共用，跑完就丢。
//!
//! 作不作数看控制流版本 `ssa.cfg().version()`，pass 不必声明"保留了哪些分析"，所以只收只看控制流的分析。支配树不在这里：
//! 它存在图里（`rw.dominators(region)`），同样按这个版本判断。键是 region，编号不重用。
//! 交出的是 `Rc`：pass 拿着旧结果继续改 IR，与自己在开头算一次相同。debug 构建命中时重算一遍比对。

use alloc::rc::Rc;
use alloc::vec::Vec;

use mlircontext::{IdMap, RegionId};

use super::Loop;

/// 缓存本身，见模块说明
#[derive(Default)]
pub(crate) struct Analyses {
    /// region → （算的时候的控制流版本，自然循环）
    pub(super) loops: IdMap<RegionId, (u64, Rc<Vec<Loop>>)>,
}
