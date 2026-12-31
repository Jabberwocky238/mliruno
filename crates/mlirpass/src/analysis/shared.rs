//! pass 拿到的改写器 [`PassRewriter`]：带着整条流水线共用的行为表与这份 IR 的分析缓存，不记改动。

use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::RefCell;

use mlircontext::{RegionId, StaticSingleAssignment, ValueId};
use mlirformat::Dialects;

use super::analyses::Analyses;
use super::{Loop, loops};
use crate::Behaviors;
use crate::behaviors::WithBehaviors;
use crate::rewriter::{Change, Listen, Rewriter};

/// pass 用的监听者：不听改动，只带着共用的东西
#[derive(Clone, Copy)]
pub struct Shared<'s> {
    behaviors: &'s Behaviors,
    analyses: &'s RefCell<Analyses>,
}

/// pass 用的改写器：[`Pass::run`](crate::Pass::run) 的参数。套规则时用 [`Rewriter::tracked`] 借出记改动的那一种
pub type PassRewriter<'s, 'a> = Rewriter<'s, 'a, Shared<'s>>;

impl<'s> Shared<'s> {
    fn new(behaviors: &'s Behaviors, analyses: &'s RefCell<Analyses>) -> Self {
        Self { behaviors, analyses }
    }

    /// 在一份单独的 IR 上开始：缓存是空的，`f` 跑完就丢。`behaviors` 须是按 `dialects` 建的
    pub(crate) fn over<R>(ssa: &mut StaticSingleAssignment<'_>, dialects: &Dialects, behaviors: &Behaviors, f: impl FnOnce(&mut PassRewriter<'_, '_>) -> R) -> R {
        let (ctx, analyses) = (ssa.ctx().clone(), RefCell::new(Analyses::default()));
        f(&mut Rewriter::new(ssa, &ctx, dialects, Shared::new(behaviors, &analyses)))
    }
}

impl PassRewriter<'_, '_> {
    /// region `r` 的自然循环，里层在前（见 [`loops`]）；控制流没变就给现成的
    pub(crate) fn loops(&mut self, r: RegionId) -> Rc<Vec<Loop>> {
        let version = self.ssa().cfg().version();
        let held = self.listener().analyses.borrow().loops.get(&r).filter(|x| x.0 == version).map(|x| x.1.clone());
        if held.is_some() && !cfg!(debug_assertions) {
            return held.expect("刚看过有");
        }
        let dt = self.dominators(r);
        let new = Rc::new(loops(dt.ir().cfg(), &dt));
        if let Some(l) = held {
            assert!(l == new, "循环的缓存过时了：控制流变了而版本号没变");
            return l;
        }
        self.listener().analyses.borrow_mut().loops.insert(r, (version, new.clone()));
        new
    }
}

impl Listen for Shared<'_> {
    const ACTIVE: bool = false;

    fn change(&mut self, _: Change) {}

    fn replaced(&mut self, _: ValueId, _: ValueId) {}
}

impl<'s> WithBehaviors<'s> for Shared<'s> {
    fn behaviors(&self) -> &'s Behaviors {
        self.behaviors
    }
}
