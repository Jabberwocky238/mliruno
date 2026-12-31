//! 分析结果的缓存 [`Analyses`]：每个借出的子 IR（通常是一个函数）一份，在它上面依次跑的 pass 共用，跑完就丢。
//!
//! - 作不作数看版本号，pass 不必声明"保留了哪些分析"：只看控制流的比 `ssa.cfg().version()`。
//! - 键是 region。region 的编号不重用，pass 把函数换成新 op 时自然不命中。
//! - 交出的是 `Rc`：pass 拿着旧结果继续改 IR，与自己在开头算一次相同。
//! - 每种分析一个固定字段。debug 构建命中时重算一遍比对，不一致就 panic。

use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::RefCell;

use mlircontext::{IdMap, RegionId, StaticSingleAssignment};

use super::{Cfg, Loop, loops};

/// 缓存本身，见模块说明
#[derive(Default)]
pub(crate) struct Analyses {
    cfg: Memo<Option<Rc<Cfg>>>,
    loops: Memo<Rc<Vec<Loop>>>,
}

/// 一种分析的结果：各 region 至多一份，记着算的时候的版本
struct Memo<T>(RefCell<IdMap<RegionId, (u64, T)>>);

impl<T> Default for Memo<T> {
    fn default() -> Self {
        Self(RefCell::new(IdMap::default()))
    }
}

impl<T: Clone> Memo<T> {
    /// region `r` 在版本 `version` 下的结果：有就给，没有或过时才用 `make` 算
    fn get(&self, r: RegionId, version: u64, same: impl Fn(&T, &T) -> bool, make: impl Fn() -> T) -> T {
        let held = self.0.borrow().get(&r).filter(|(v, _)| *v == version).map(|(_, t)| t.clone());
        if let Some(t) = held {
            debug_assert!(same(&t, &make()), "分析缓存过时了：IR 变了而版本号没变");
            return t;
        }
        let t = make();
        self.0.borrow_mut().insert(r, (version, t.clone()));
        t
    }
}

/// 某一刻的 IR 上的缓存（见 [`Rewriter::analyses`](crate::Rewriter)）；交出的结果不占着 IR
pub(crate) struct Cached<'r, 'a> {
    pub(super) all: &'r Analyses,
    pub(super) ssa: &'r StaticSingleAssignment<'a>,
}

impl Cached<'_, '_> {
    /// region `r` 的控制流图与支配树；没有块时为 `None`
    pub(crate) fn cfg(&self, r: RegionId) -> Option<Rc<Cfg>> {
        self.all.cfg.get(r, self.ssa.cfg().version(), |a, b| a == b, || Cfg::new(self.ssa, r).map(Rc::new))
    }

    /// region `r` 的自然循环（内层在前，见 [`loops`]）；没有块时为空
    pub(crate) fn loops(&self, r: RegionId) -> Rc<Vec<Loop>> {
        self.all.loops.get(r, self.ssa.cfg().version(), |a, b| a == b, || Rc::new(self.cfg(r).map_or_else(Vec::new, |c| loops(&c))))
    }
}
