//! pass 拿到的改写器 [`PassRewriter`]：带着整条流水线共用的行为表与这份 IR 的分析缓存，不记改动。

use mlircontext::{StaticSingleAssignment, ValueId};
use mlirformat::Dialects;

use super::analyses::{Analyses, Cached};
use crate::Behaviors;
use crate::behaviors::WithBehaviors;
use crate::rewriter::{Change, Listen, Rewriter};

/// pass 用的监听者：不听改动，只带着共用的东西
#[derive(Clone, Copy)]
pub struct Shared<'s> {
    behaviors: &'s Behaviors,
    analyses: &'s Analyses,
}

/// pass 用的改写器：[`Pass::run`](crate::Pass::run) 的参数。套规则时用 [`Rewriter::tracked`] 借出记改动的那一种
pub type PassRewriter<'s, 'a> = Rewriter<'s, 'a, Shared<'s>>;

impl<'s> Shared<'s> {
    fn new(behaviors: &'s Behaviors, analyses: &'s Analyses) -> Self {
        Self { behaviors, analyses }
    }

    /// 在一份单独的 IR 上开始：缓存是空的，`f` 跑完就丢。`behaviors` 须是按 `dialects` 建的
    pub(crate) fn over<R>(ssa: &mut StaticSingleAssignment<'_>, dialects: &Dialects, behaviors: &Behaviors, f: impl FnOnce(&mut PassRewriter<'_, '_>) -> R) -> R {
        let (ctx, analyses) = (ssa.ctx().clone(), Analyses::default());
        f(&mut Rewriter::new(ssa, &ctx, dialects, Shared::new(behaviors, &analyses)))
    }
}

impl<'a> PassRewriter<'_, 'a> {
    /// 这份 IR 的分析：有效就给现成的，IR 变了才重算
    pub(crate) fn analyses(&self) -> Cached<'_, 'a> {
        Cached { all: self.listener().analyses, ssa: self.ssa() }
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
