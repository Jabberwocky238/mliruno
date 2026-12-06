//! 行为"改写规则"：以某个 op 为根、匹配一片 IR 并改写（MLIR 的 `RewritePattern`）。
//!
//! - [`Rule`]：一条规则一个类型，绑定根 op 类型、带优先级；一个 op 可以有多条，外部 crate 也能给已有 op 加。
//! - [`RuleTable`]：按根 op 名分组、组内按优先级从大到小（同优先级按登记先后）排好，由用到它的 pass 保存。
//! - [`Rewriter`]：规则只能经它改 IR；它记下每一处改动（新建、修改、删除），规则返回后由驱动读取，决定哪些 op
//!   要再看一遍。没有回调。

mod arith;
mod cf;
#[cfg(test)]
mod test_arith;
#[cfg(test)]
mod test_cf;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, Context, Op, OpId, OperationState, ValueId};
use mlirformat::{At, Dialects, SsaCfg};

use crate::{BranchTable, FoldTable};

/// 一条改写规则：根是 `Root` 类型的 op
pub trait Rule<'a>: Send + Sync {
    /// 根 op
    type Root: Op<'a>;
    /// 优先级：同一个根上大的先试（MLIR 的 benefit；DRR 规则是源模式里 op 的个数）
    const BENEFIT: u16 = 1;

    /// 匹配并改写以 `op`（结构体为 `root`）为根的 IR；匹配不上返回 `false`，此时不得改动任何东西
    fn rewrite(&self, root: &Self::Root, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool;
}

/// 一处改动：驱动据此决定哪些 op 要再看一遍
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Change {
    /// 新建（已插入）的 op
    Inserted(OpId),
    /// 原地改过的 op（操作数、属性等）
    Modified(OpId),
    /// 删掉的 op（连同 region 里的 op）；`revisit`：删之前，操作数剩余使用不超过两个的定义 op
    Erased { ops: Vec<OpId>, revisit: Vec<OpId> },
}

/// 规则改 IR 的唯一途径：包着 SSA，记下每一处改动
pub struct Rewriter<'s, 'a> {
    ssa: &'s mut SsaCfg<'a>,
    ctx: &'s Context,
    dialects: &'s Dialects,
    fold: &'s FoldTable,
    branch: &'s BranchTable,
    log: Vec<Change>,
}

impl<'s, 'a> Rewriter<'s, 'a> {
    pub(crate) fn new(ssa: &'s mut SsaCfg<'a>, ctx: &'s Context, dialects: &'s Dialects, fold: &'s FoldTable, branch: &'s BranchTable) -> Self {
        Self {
            ssa,
            ctx,
            dialects,
            fold,
            branch,
            log: Vec::new(),
        }
    }

    /// 读 IR
    pub fn ssa(&self) -> &SsaCfg<'a> {
        self.ssa
    }

    pub fn ctx(&self) -> &Context {
        self.ctx
    }

    /// `v` 由 op `T` 定义时取出它
    pub fn def<T: Op<'a>>(&self, v: ValueId) -> Option<T> {
        self.ssa.get::<T>(self.ssa.defining_op(v)?)
    }

    /// `v` 由常量 op（`ConstantLike`）定义时它的值（MLIR 的 `m_Constant`）
    pub fn constant(&self, v: ValueId) -> Option<Attribute<'static>> {
        self.fold.constant_value(self.ctx, self.ssa, self.ssa.defining_op(v)?)
    }

    /// 终结符 `op` 传给第 `i` 个后继的操作数（分支行为）；不知道时为 `None`
    pub fn successor_operands(&self, op: OpId, i: usize) -> Option<Vec<ValueId>> {
        self.branch.operands(self.ssa, op, i)
    }

    /// 在 `before` 之前新建 op `t`，返回它
    pub fn create<T: Op<'a>>(&mut self, t: &T, before: OpId) -> OpId {
        self.create_state(alloc::format!("{}.{}", T::DIALECT, T::NAME), t.state(), before)
    }

    /// 在 `before` 之前按完整 op 名与状态新建 op（登记的 op 编号由名字查出）
    pub(crate) fn create_state(&mut self, name: String, mut st: OperationState<'a>, before: OpId) -> OpId {
        st.kind = self.dialects.kind_of(&name);
        let op = self.ssa.create(name, st);
        self.ssa.insert(op, At::Before(before));
        self.log.push(Change::Inserted(op));
        op
    }

    /// 把 op `t`（与 `op` 同名、分组不变）原地写回 `op`
    pub fn update<T: Op<'a>>(&mut self, op: OpId, t: &T) -> bool {
        let ok = self.ssa.update(op, t).is_ok();
        if ok {
            self.log.push(Change::Modified(op));
        }
        ok
    }

    /// 把 `op` 的第 `i` 个操作数原地改成 `v`
    pub fn set_operand(&mut self, op: OpId, i: usize, v: ValueId) {
        self.ssa.set_operand(op, i, v);
        self.log.push(Change::Modified(op));
    }

    /// 把块 `src` 并到 `dest` 末尾：`src` 的块参数改用 `args`，op 依次挪过去（各算新插入），再删掉 `src`。
    /// `src` 不得再是谁的后继
    pub fn merge_blocks(&mut self, src: BlockId, dest: BlockId, args: &[ValueId]) {
        for (a, &v) in self.ssa.args(src).to_vec().into_iter().zip(args) {
            self.replace_all_uses(a, v);
        }
        for o in self.ssa.block_ops(src).collect::<Vec<_>>() {
            self.ssa.move_op(o, At::End(dest));
            self.log.push(Change::Inserted(o));
        }
        self.ssa.erase_block(src);
    }

    /// `old` 的使用全部改成 `new`；每个使用者算作修改
    pub fn replace_all_uses(&mut self, old: ValueId, new: ValueId) {
        let users: Vec<OpId> = self.ssa.uses(old).iter().map(|u| u.op).collect();
        self.ssa.replace_all_uses(old, new);
        self.log.extend(users.into_iter().map(Change::Modified));
    }

    /// `op` 的各结果改用 `with`，再删掉 `op`
    pub fn replace(&mut self, op: OpId, with: &[ValueId]) {
        for (old, &new) in self.ssa.results(op).to_vec().into_iter().zip(with) {
            self.replace_all_uses(old, new);
        }
        self.erase(op);
    }

    /// 删掉 `op`（连同 region 里的 op）
    pub fn erase(&mut self, op: OpId) {
        let ops: Vec<OpId> = self.ssa.preorder(op).collect();
        let mut revisit = Vec::new();
        for &x in &ops {
            for &v in self.ssa.operands(x) {
                let Some(d) = self.ssa.defining_op(v) else { continue };
                if ops.contains(&d) {
                    continue;
                }
                // 删掉 x 后这个值最多还剩一个使用者：它可能可以删掉，或有新的化简机会
                let mut others = self.ssa.uses(v).iter().map(|u| u.op).filter(|&u| u != x);
                let first = others.next();
                if others.any(|u| Some(u) != first) {
                    continue;
                }
                revisit.push(d);
            }
        }
        self.ssa.erase(op);
        self.log.push(Change::Erased { ops, revisit });
    }

    pub(crate) fn into_log(self) -> Vec<Change> {
        self.log
    }
}

trait RuleHandler: Send + Sync {
    fn benefit(&self) -> u16;
    fn apply<'a>(&self, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool;
}

struct Typed<R>(R);

impl<R: for<'a> Rule<'a>> RuleHandler for Typed<R> {
    fn benefit(&self) -> u16 {
        <R as Rule<'static>>::BENEFIT
    }

    fn apply<'a>(&self, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(root) = rw.ssa().get::<<R as Rule<'a>>::Root>(op) else { return false };
        self.0.rewrite(&root, op, rw)
    }
}

/// 改写规则表：完整根 op 名 → 规则（按优先级从大到小）。由用到它的 pass 保存
#[derive(Default)]
pub struct RuleTable {
    rules: BTreeMap<String, Vec<Box<dyn RuleHandler>>>,
}

impl RuleTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言规范化规则的表
    pub fn upstream() -> Self {
        let mut t = Self::new();
        arith::register(&mut t);
        cf::register(&mut t);
        t
    }

    /// 登记一条规则；同优先级的排在已登记的之后
    pub fn add<R: for<'a> Rule<'a> + 'static>(&mut self, rule: R) -> &mut Self {
        let root = <<R as Rule<'static>>::Root as Op<'static>>::DIALECT;
        let name = alloc::format!("{root}.{}", <<R as Rule<'static>>::Root as Op<'static>>::NAME);
        let list = self.rules.entry(name).or_default();
        let b = <R as Rule<'static>>::BENEFIT;
        let at = list.iter().position(|h| h.benefit() < b).unwrap_or(list.len());
        list.insert(at, Box::new(Typed(rule)));
        self
    }

    /// 依次试以 `op` 为根的规则，第一条成功的生效；有改写返回 `true`
    pub(crate) fn apply(&self, op: OpId, rw: &mut Rewriter<'_, '_>) -> bool {
        let Some(list) = self.rules.get(&**rw.ssa().op(op).name()) else { return false };
        list.iter().any(|h| h.apply(op, rw))
    }
}
