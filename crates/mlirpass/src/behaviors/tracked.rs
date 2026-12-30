//! 规则拿到的改写器 [`RuleRewriter`]：监听者 [`Tracked`] 记下每一处改动，规则返回后由驱动读取，决定哪些 op 要再看一遍。
//!
//! 带着行为表的监听者都实现 [`WithBehaviors`]，[`Rewriter`] 上与行为有关的方法只对它们有。

use alloc::vec::Vec;

use mlircontext::{OpId, StaticSingleAssignment, ValueId};
use mlirformat::Dialects;

use super::rewrite::{BranchMap, DomMemo};
use super::{Behaviors, Branches};
use crate::rewriter::{Change, Listen, Rewriter};

/// 带着行为表的监听者
pub trait WithBehaviors<'s>: Listen {
    /// 行为表：借用的时间与改写器无关
    fn behaviors(&self) -> &'s Behaviors;
}

/// 规则用的改写器
pub type RuleRewriter<'s, 'a> = Rewriter<'s, 'a, Tracked<'s>>;

/// 规则用的监听者：记改动，另带规则驱动给规则用的东西
pub struct Tracked<'s> {
    behaviors: &'s Behaviors,
    log: Vec<Change>,
    /// 本次 [`RuleTable::apply`](super::RuleTable::apply) 里算过的 region 分支数据流（op 与结果）：同一个根上的几条通用规则共用；
    /// 规则匹配不上时不改 IR，所以在一次 `apply` 之内一直有效
    branch_map: Option<(OpId, Option<BranchMap>)>,
    /// 转换开始前就有的 `builtin.unrealized_conversion_cast`（升序）：物化时不复用（同 MLIR：转换驱动只复用自己物化的）
    old_casts: &'s [OpId],
    /// 驱动给的支配关系缓存（见 [`DomMemo`]）；没有时规则自己现算
    dom_memo: Option<&'s DomMemo>,
    /// 规则导出开着时：生效的规则的类型名、"旧值的使用全部改成新值"的记录；关着时不记
    trace: Option<Trace>,
}

/// 规则导出用的记录
#[derive(Default)]
pub(crate) struct Trace {
    pub(crate) fired: Option<&'static str>,
    pub(crate) replaced: Vec<(ValueId, ValueId)>,
}

impl<'s> Tracked<'s> {
    pub(crate) fn new(behaviors: &'s Behaviors) -> Self {
        Self { behaviors, log: Vec::new(), branch_map: None, old_casts: &[], dom_memo: None, trace: None }
    }
}

impl Listen for Tracked<'_> {
    const ACTIVE: bool = true;

    fn change(&mut self, c: Change) {
        self.log.push(c);
    }

    fn replaced(&mut self, old: ValueId, new: ValueId) {
        if let Some(t) = &mut self.trace {
            t.replaced.push((old, new));
        }
    }
}

impl<'s> WithBehaviors<'s> for Tracked<'s> {
    fn behaviors(&self) -> &'s Behaviors {
        self.behaviors
    }
}

impl<'s, 'a, L: WithBehaviors<'s>> Rewriter<'s, 'a, L> {
    /// 行为表
    pub fn behaviors(&self) -> &'s Behaviors {
        self.listener().behaviors()
    }

    /// 把分支 op `op` 传给第 `k` 个后继的操作数换成 `vs`；改不了返回 `false`
    pub(crate) fn set_branch_operands(&mut self, op: OpId, k: usize, vs: Vec<ValueId>) -> bool {
        let branches: Branches<'s> = self.behaviors().branch();
        self.modify(op, |ssa| branches.set_operands(ssa, op, k, vs))
    }
}

impl<'s, 'a> RuleRewriter<'s, 'a> {
    /// 按 `behaviors` 给规则用的改写器
    pub(crate) fn for_rules(ssa: &'s mut StaticSingleAssignment<'a>, dialects: &'s Dialects, ctx: &'s mlircontext::Context, behaviors: &'s Behaviors) -> Self {
        Self::new(ssa, ctx, dialects, Tracked::new(behaviors))
    }

    /// 规则导出：记下生效的规则与值的顶替
    pub(crate) fn with_trace(mut self) -> Self {
        self.listener_mut().trace = Some(Trace::default());
        self
    }

    /// 见 [`Self::with_trace`]
    pub(crate) fn trace(&self) -> Option<&Trace> {
        self.listener().trace.as_ref()
    }

    /// 规则 `name` 生效了（见 [`Self::with_trace`]）
    pub(super) fn fired(&mut self, name: &'static str) {
        if let Some(t) = &mut self.listener_mut().trace {
            t.fired = Some(name);
        }
    }

    /// 带上驱动的支配关系缓存（见 [`DomMemo`]）
    pub(crate) fn with_dom_memo(mut self, m: &'s DomMemo) -> Self {
        self.listener_mut().dom_memo = Some(m);
        self
    }

    /// 驱动给的支配关系缓存
    pub(crate) fn dom_memo(&self) -> Option<&'s DomMemo> {
        self.listener().dom_memo
    }

    /// 转换用：`old`（升序）是转换开始前就有的转换，物化时不复用
    pub(crate) fn keep_old_casts(mut self, old: &'s [OpId]) -> Self {
        self.listener_mut().old_casts = old;
        self
    }

    /// 见 [`Self::keep_old_casts`]
    pub(crate) fn old_casts(&self) -> &'s [OpId] {
        self.listener().old_casts
    }

    /// 本次 `apply` 里存下的 region 分支数据流
    pub(super) fn branch_map(&mut self) -> &mut Option<(OpId, Option<BranchMap>)> {
        &mut self.listener_mut().branch_map
    }

    /// 改完了，取出改动
    pub(crate) fn into_log(self) -> Vec<Change> {
        self.into_listener().log
    }
}
