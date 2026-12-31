//! pass 拿到的改写器 [`PassRewriter`]：带着整条流水线共用的行为表，不记改动。

use mlircontext::ValueId;

use crate::Behaviors;
use crate::behaviors::WithBehaviors;
use crate::rewriter::{Change, Listen, Rewriter};

/// pass 用的监听者：不听改动，只带着共用的东西
#[derive(Clone, Copy)]
pub struct Shared<'s> {
    behaviors: &'s Behaviors,
}

/// pass 用的改写器：[`Pass::run`](crate::Pass::run) 的参数。套规则时用 [`Rewriter::tracked`] 借出记改动的那一种
pub type PassRewriter<'s, 'a> = Rewriter<'s, 'a, Shared<'s>>;

impl<'s> Shared<'s> {
    pub(crate) fn new(behaviors: &'s Behaviors) -> Self {
        Self { behaviors }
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
