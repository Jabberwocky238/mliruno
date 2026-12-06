//! 区域化简（MLIR `RegionUtils.cpp` 的 `eraseUnreachableBlocks` / `runRegionDCE` / `mergeIdenticalBlocks` /
//! `dropRedundantArguments`），由 [`Canonicalize`](super::Canonicalize) 每轮调用，做法与 MLIR 一致：
//!
//! - 删不可达块：各 region（含嵌套的）里从入口块走不到的块。
//! - 区域 DCE：先假定一切都死，从终结符、有副作用的 op 出发反推活的 op 与块参数，到不动点为止；删掉死的 op、
//!   死的块参数（入口块的不删）以及前驱传给它们的操作数。传给后继的操作数单独算活：只有对应的块参数活着才算。
//! - 合并相同块（[`RegionSimplify::Aggressive`]）：后继相同、op 逐个等价的非入口块并成一个；只在区域外取值
//!   不同的操作数改成新的块参数，由各前驱传入。
//! - 删冗余块参数（[`RegionSimplify::Aggressive`]）：所有前驱都传同一个值的块参数换成那个值。
//!
//! 改写前驱的操作数要用分支行为（[`BranchTable`]）；查不到的终结符按最坏情况：它的后继的块参数都算活，
//! 它所在的块、它的后继不参与合并与删参数。

use std::collections::{BTreeSet, HashMap, HashSet};

use mlircontext::{BlockId, Context, IdMap, IdSet, OpId, Part, RegionId, Traits, ValueId};
use mlirformat::{Def, SsaCfg};

use crate::{Behaviors, BranchTable};

/// 区域化简做到哪一步（MLIR 的 `GreedySimplifyRegionLevel`，不含 `Disabled`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RegionSimplify {
    /// 删不可达块、区域 DCE（mlir-opt `--canonicalize` 的默认）
    #[default]
    Normal,
    /// 再加上合并相同块、删冗余块参数（`region-simplify=aggressive`）
    Aggressive,
}

pub(super) struct Simplifier<'p> {
    pub(super) ctx: &'p Context,
    pub(super) behaviors: &'p Behaviors,
    /// 不进入这些 op 的 region（已各自化简到不动点的隔离 op）
    pub(super) skip: &'p IdSet<OpId>,
}

/// 块的终结符的后继
fn successors(ssa: &SsaCfg<'_>, b: BlockId) -> Vec<BlockId> {
    ssa.last_op(b).map(|t| ssa.successors(t).to_vec()).unwrap_or_default()
}

/// op 的各 region（`skip` 中的 op 不进入）
fn nested(ssa: &SsaCfg<'_>, o: OpId, skip: &IdSet<OpId>) -> Vec<RegionId> {
    if skip.contains(&o) {
        return Vec::new();
    }
    ssa.regions(o).to_vec()
}

/// 从 `entry` 出发的 CFG 后序（后继按顺序先走第一个；同 `llvm::post_order`）
fn post_order(ssa: &SsaCfg<'_>, entry: BlockId) -> Vec<BlockId> {
    let mut seen = HashSet::from([entry]);
    let mut out = Vec::new();
    let mut stack = vec![(entry, 0usize)];
    while let Some(&mut (b, ref mut i)) = stack.last_mut() {
        let succ = successors(ssa, b);
        if let Some(&s) = succ.get(*i) {
            *i += 1;
            if seen.insert(s) {
                stack.push((s, 0));
            }
        } else {
            out.push(b);
            stack.pop();
        }
    }
    out
}

/// 值所在的块
fn block_of(ssa: &SsaCfg<'_>, v: ValueId) -> Option<BlockId> {
    match ssa.def(v) {
        Def::Arg(b, _) => Some(b),
        Def::Result(o, _) => ssa.parent_block(o),
        Def::Forward => None,
    }
}

/// 值有不直接在块 `b` 里的使用者（嵌在 `b` 里 op 的 region 中的也算；同 MLIR 的 `isUsedOutsideOfBlock`）
fn used_outside(ssa: &SsaCfg<'_>, v: ValueId, b: BlockId) -> bool {
    ssa.uses(v).iter().any(|u| ssa.parent_block(u.op) != Some(b))
}

/// 加入（已在就不加），同 `SetVector::insert`
fn insert(work: &mut Vec<RegionId>, r: RegionId) {
    if !work.contains(&r) {
        work.push(r);
    }
}

/// 删不可达块；删了返回 `true`
pub(super) fn erase_unreachable_blocks(ssa: &mut SsaCfg<'_>, regions: &[RegionId], skip: &IdSet<OpId>) -> bool {
    let mut work = regions.to_vec();
    let mut erased = false;
    while let Some(r) = work.pop() {
        let blocks = ssa.blocks(r).to_vec();
        let Some(&entry) = blocks.first() else { continue };
        if blocks.len() == 1 {
            for o in ssa.block_ops(entry).collect::<Vec<_>>() {
                work.extend(nested(ssa, o, skip));
            }
            continue;
        }
        let mut reachable = HashSet::from([entry]);
        let mut stack = vec![entry];
        while let Some(b) = stack.pop() {
            for s in successors(ssa, b) {
                if reachable.insert(s) {
                    stack.push(s);
                }
            }
        }
        let mut dead = Vec::new();
        for b in blocks {
            if !reachable.contains(&b) {
                dead.push(b);
                continue;
            }
            for o in ssa.block_ops(b).collect::<Vec<_>>() {
                work.extend(nested(ssa, o, skip));
            }
        }
        if !dead.is_empty() {
            ssa.erase_blocks(&dead);
            erased = true;
        }
    }
    erased
}

/// 已证明活着的值与 op（结果按 op 算）
#[derive(Default)]
struct Live {
    values: IdSet<ValueId>,
    ops: IdSet<OpId>,
    changed: bool,
}

impl Live {
    fn op(&mut self, o: OpId) {
        self.changed |= self.ops.insert(o);
    }

    fn value(&mut self, ssa: &SsaCfg<'_>, v: ValueId) {
        match ssa.def(v) {
            Def::Result(o, _) => self.op(o),
            _ => self.changed |= self.values.insert(v),
        }
    }

    fn has(&self, ssa: &SsaCfg<'_>, v: ValueId) -> bool {
        match ssa.def(v) {
            Def::Result(o, _) => self.ops.contains(&o),
            _ => self.values.contains(&v),
        }
    }
}

impl Simplifier<'_> {
    /// 一次完整的区域化简（删不可达块、区域 DCE，`merge` 时再合并相同块、删冗余块参数）；有改动返回 `true`
    pub(super) fn simplify(&self, ssa: &mut SsaCfg<'_>, regions: &[RegionId], merge: bool) -> bool {
        let blocks = erase_unreachable_blocks(ssa, regions, self.skip);
        let dce = self.region_dce(ssa, regions);
        let (mut merged, mut dropped) = (false, false);
        if merge {
            merged = self.merge_identical_blocks(ssa, regions);
            dropped = self.drop_redundant_arguments(ssa, regions);
        }
        blocks || dce || merged || dropped
    }

    // ---- 区域 DCE ----

    /// 删了 op 返回 `true`（只删块参数、后继操作数不算，同 MLIR）
    fn region_dce(&self, ssa: &mut SsaCfg<'_>, regions: &[RegionId]) -> bool {
        let mut live = Live::default();
        loop {
            live.changed = false;
            for &r in regions {
                self.propagate_region(ssa, r, &mut live);
            }
            if !live.changed {
                break;
            }
        }
        let mut dead = Vec::new();
        let mut visited = Vec::new();
        for &r in regions {
            self.collect_dead(ssa, r, &live, &mut dead, &mut visited);
        }
        ssa.erase_ops(&dead);
        // 入口块的参数与外面的 op 另有约定，不删
        for (r, blocks) in visited {
            let entry = ssa.blocks(r).first().copied();
            for b in blocks {
                if Some(b) == entry {
                    continue;
                }
                let args = ssa.args(b).to_vec();
                for (i, a) in args.into_iter().enumerate().rev() {
                    if !live.has(ssa, a) {
                        ssa.erase_arg(b, i);
                    }
                }
            }
        }
        !dead.is_empty()
    }

    fn propagate_region(&self, ssa: &SsaCfg<'_>, r: RegionId, live: &mut Live) {
        let Some(&entry) = ssa.blocks(r).first() else { return };
        for b in post_order(ssa, entry) {
            // 先看块里的 op 再看块参数：尽量先看使用再看定义
            let ops: Vec<OpId> = ssa.block_ops(b).collect();
            for o in ops.into_iter().rev() {
                self.propagate_op(ssa, o, live);
            }
            if b == entry {
                continue;
            }
            for &a in ssa.args(b) {
                if !live.has(ssa, a) {
                    self.process_value(ssa, a, live);
                }
            }
        }
    }

    fn propagate_op(&self, ssa: &SsaCfg<'_>, o: OpId, live: &mut Live) {
        for r in nested(ssa, o, self.skip) {
            self.propagate_region(ssa, r, live);
        }
        if self.ctx.has_trait(ssa.op(o), Traits::IS_TERMINATOR) {
            // 终结符总是活的；不知道它传给后继什么时，后继的块参数都算活
            live.op(o);
            if !self.behaviors.branch().is_branch(ssa, o) {
                for s in ssa.successors(o).to_vec() {
                    for &a in ssa.args(s) {
                        live.value(ssa, a);
                    }
                }
            }
            return;
        }
        if live.ops.contains(&o) {
            return;
        }
        if !self.behaviors.effects().would_be_trivially_dead(self.ctx, ssa, o) {
            live.op(o);
            return;
        }
        for &v in ssa.results(o) {
            self.process_value(ssa, v, live);
        }
    }

    /// 有活的使用者就活；终结符传给后继的操作数，只在对应的块参数活着时算
    fn process_value(&self, ssa: &SsaCfg<'_>, v: ValueId, live: &mut Live) {
        let mut users: Vec<OpId> = ssa.uses(v).iter().map(|u| u.op).collect();
        users.dedup();
        let proved = users.into_iter().any(|u| live.ops.contains(&u) && self.live_uses_in(ssa, v, u, live) > 0);
        if proved {
            live.value(ssa, v);
        }
    }

    /// `u` 对 `v` 的使用里，有几处不是传给死块参数的
    fn live_uses_in(&self, ssa: &SsaCfg<'_>, v: ValueId, u: OpId, live: &Live) -> usize {
        let all = ssa.operands(u).iter().filter(|&&x| x == v).count();
        if !self.ctx.has_trait(ssa.op(u), Traits::IS_TERMINATOR) || !self.behaviors.branch().is_branch(ssa, u) {
            return all;
        }
        let mut dead = 0;
        for (i, &s) in ssa.successors(u).iter().enumerate() {
            let Some(vs) = self.behaviors.branch().operands(ssa, u, i) else { continue };
            for (k, &x) in vs.iter().enumerate() {
                if x == v && ssa.args(s).get(k).is_some_and(|&a| !live.has(ssa, a)) {
                    dead += 1;
                }
            }
        }
        all - dead
    }

    /// 收集 region `r` 里死的 op（活的 op 往里递归），并删掉前驱传给死块参数的操作数
    fn collect_dead(&self, ssa: &mut SsaCfg<'_>, r: RegionId, live: &Live, dead: &mut Vec<OpId>, visited: &mut Vec<(RegionId, Vec<BlockId>)>) {
        let Some(&entry) = ssa.blocks(r).first() else { return };
        let single = ssa.blocks(r).len() == 1;
        let order = post_order(ssa, entry);
        for &b in &order {
            if !single && let Some(t) = ssa.last_op(b) {
                self.erase_successor_operands(ssa, t, live);
            }
            let ops: Vec<OpId> = ssa.block_ops(b).collect();
            for o in ops.into_iter().rev() {
                if !live.ops.contains(&o) {
                    dead.push(o);
                } else {
                    for nr in nested(ssa, o, self.skip) {
                        self.collect_dead(ssa, nr, live, dead, visited);
                    }
                }
            }
        }
        visited.push((r, order));
    }

    fn erase_successor_operands(&self, ssa: &mut SsaCfg<'_>, t: OpId, live: &Live) {
        if !self.behaviors.branch().is_branch(ssa, t) {
            return;
        }
        let succs = ssa.successors(t).to_vec();
        for (i, &s) in succs.iter().enumerate().rev() {
            let Some(vs) = self.behaviors.branch().operands(ssa, t, i) else { continue };
            let args = ssa.args(s);
            let kept: Vec<ValueId> = vs.iter().enumerate().filter(|&(k, _)| args.get(k).is_none_or(|&a| live.has(ssa, a))).map(|(_, &v)| v).collect();
            if kept.len() != vs.len() {
                self.behaviors.branch().set_operands(ssa, t, i, kept);
            }
        }
    }

    // ---- 合并相同块 ----

    fn merge_identical_blocks(&self, ssa: &mut SsaCfg<'_>, regions: &[RegionId]) -> bool {
        let mut work: Vec<RegionId> = Vec::new();
        for &r in regions {
            insert(&mut work, r);
        }
        let mut any = false;
        while let Some(r) = work.pop() {
            if self.merge_region(ssa, r) {
                insert(&mut work, r);
                any = true;
            }
            for b in ssa.blocks(r).to_vec() {
                for o in ssa.block_ops(b).collect::<Vec<_>>() {
                    for nr in nested(ssa, o, self.skip) {
                        insert(&mut work, nr);
                    }
                }
            }
        }
        any
    }

    fn merge_region(&self, ssa: &mut SsaCfg<'_>, r: RegionId) -> bool {
        let blocks = ssa.blocks(r).to_vec();
        if blocks.len() <= 1 {
            return false;
        }
        // 非入口块按后继分组
        let mut groups: Vec<(Vec<BlockId>, Vec<BlockId>)> = Vec::new();
        for &b in &blocks[1..] {
            let s = successors(ssa, b);
            match groups.iter_mut().find(|g| g.0 == s) {
                Some(g) => g.1.push(b),
                None => groups.push((s, vec![b])),
            }
        }
        let mut merged = false;
        for (_, group) in groups {
            if group.len() == 1 {
                continue;
            }
            let mut clusters: Vec<Cluster> = Vec::new();
            for b in group {
                // 带非空 region 的 op、块参数在块外有使用的块不合并
                let has_region = ssa.block_ops(b).any(|o| ssa.regions(o).iter().any(|&nr| !ssa.blocks(nr).is_empty()));
                if has_region || ssa.args(b).iter().any(|&a| used_outside(ssa, a, b)) {
                    continue;
                }
                let data = Equivalence::new(ssa, b);
                if !clusters.iter_mut().any(|c| c.add(ssa, &data)) {
                    clusters.push(Cluster::new(data));
                }
            }
            for c in clusters {
                merged |= c.merge(ssa, self.behaviors.branch());
            }
        }
        merged
    }

    // ---- 删冗余块参数 ----

    fn drop_redundant_arguments(&self, ssa: &mut SsaCfg<'_>, regions: &[RegionId]) -> bool {
        let mut work: Vec<RegionId> = Vec::new();
        for &r in regions {
            insert(&mut work, r);
        }
        let mut any = false;
        while let Some(r) = work.pop() {
            for b in ssa.blocks(r).to_vec() {
                any |= self.drop_block_arguments(ssa, b);
                for o in ssa.block_ops(b).collect::<Vec<_>>() {
                    for nr in nested(ssa, o, self.skip) {
                        insert(&mut work, nr);
                    }
                }
            }
        }
        any
    }

    fn drop_block_arguments(&self, ssa: &mut SsaCfg<'_>, b: BlockId) -> bool {
        let preds = ssa.preds(b).to_vec();
        let args = ssa.args(b).to_vec();
        let mut erase = Vec::new();
        for (i, &a) in args.iter().enumerate() {
            let mut common = None;
            let mut same = true;
            for u in &preds {
                let v = self.behaviors.branch().operands(ssa, u.op, u.index as usize).and_then(|vs| vs.get(i).copied());
                let Some(v) = v else {
                    same = false;
                    break;
                };
                match common {
                    None => common = Some(v),
                    Some(c) if c != v => {
                        same = false;
                        break;
                    }
                    Some(_) => {}
                }
            }
            if let Some(c) = common
                && same
                && c != a
            {
                erase.push(i);
                ssa.replace_all_uses(a, c);
            }
        }
        for &i in erase.iter().rev() {
            ssa.erase_arg(b, i);
            for u in &preds {
                if let Some(mut vs) = self.behaviors.branch().operands(ssa, u.op, u.index as usize) {
                    vs.remove(i);
                    self.behaviors.branch().set_operands(ssa, u.op, u.index as usize, vs);
                }
            }
        }
        !erase.is_empty()
    }
}

/// 比较两块是否相同所需的数据（MLIR 的 `BlockEquivalenceData`）
struct Equivalence {
    block: BlockId,
    /// 有结果的 op → 它第一个结果的序号（块参数在前）
    order: IdMap<OpId, usize>,
}

impl Equivalence {
    fn new(ssa: &SsaCfg<'_>, block: BlockId) -> Self {
        let mut at = ssa.args(block).len();
        let mut order = IdMap::default();
        for o in ssa.block_ops(block) {
            let n = ssa.results(o).len();
            if n > 0 {
                order.insert(o, at);
                at += n;
            }
        }
        Self { block, order }
    }

    fn order_of(&self, ssa: &SsaCfg<'_>, v: ValueId) -> Option<usize> {
        match ssa.def(v) {
            Def::Arg(_, i) => Some(i as usize),
            Def::Result(o, k) => Some(self.order.get(&o)? + k as usize),
            Def::Forward => None,
        }
    }
}

/// 不看操作数的值，两个 op 等价（MLIR `OperationEquivalence::isEquivalentTo` 配 `ignoreValueEquivalence`、
/// 忽略位置）
fn equivalent(ssa: &SsaCfg<'_>, l: OpId, r: OpId) -> bool {
    let (a, b) = (ssa.op(l), ssa.op(r));
    let parts = [Part::Operands, Part::Results, Part::Successors, Part::Regions];
    if a.name() != b.name()
        || a.attrs() != b.attrs()
        || a.props() != b.props()
        || parts.iter().any(|&p| a.group_sizes(p) != b.group_sizes(p))
        || a.operands().len() != b.operands().len()
        || a.results().len() != b.results().len()
        || a.successors().len() != b.successors().len()
        || a.regions().len() != b.regions().len()
    {
        return false;
    }
    if a.operands().iter().zip(b.operands()).any(|(&x, &y)| x != y && ssa.value_type(x) != ssa.value_type(y)) {
        return false;
    }
    a.results().iter().zip(b.results()).all(|(&x, &y)| ssa.value_type(x) == ssa.value_type(y))
}

/// 要并进同一个块的一组块（MLIR 的 `BlockMergeCluster`）
struct Cluster {
    leader: Equivalence,
    blocks: Vec<BlockId>,
    /// 要换成新块参数的操作数：（op 在块里的序号，操作数序号）
    operands: BTreeSet<(usize, usize)>,
}

impl Cluster {
    fn new(leader: Equivalence) -> Self {
        Self {
            leader,
            blocks: Vec::new(),
            operands: BTreeSet::new(),
        }
    }

    /// 块 `data` 与领头块相同就加进来
    fn add(&mut self, ssa: &SsaCfg<'_>, data: &Equivalence) -> bool {
        let (lb, rb) = (self.leader.block, data.block);
        let types = |b: BlockId| ssa.args(b).iter().map(|&a| ssa.value_type(a).clone()).collect::<Vec<_>>();
        if types(lb) != types(rb) {
            return false;
        }
        let lops: Vec<OpId> = ssa.block_ops(lb).collect();
        let rops: Vec<OpId> = ssa.block_ops(rb).collect();
        if lops.len() != rops.len() {
            return false;
        }
        // 来自块外、而且是某个直接前驱终结符的结果：它不支配合并后的块，不能当作后继操作数传进来
        let valid_successor_arg = |b: BlockId, v: ValueId| {
            let Some(d) = ssa.defining_op(v) else { return true };
            let Some(p) = ssa.parent_block(d) else { return true };
            if ssa.last_op(p) != Some(d) {
                return true;
            }
            !ssa.preds(b).iter().any(|u| ssa.parent_block(u.op) == Some(p))
        };
        let mut mismatched = Vec::new();
        for (i, (&l, &r)) in lops.iter().zip(&rops).enumerate() {
            if !equivalent(ssa, l, r) {
                return false;
            }
            for (k, (&x, &y)) in ssa.operands(l).iter().zip(ssa.operands(r)).enumerate() {
                if x == y {
                    continue;
                }
                if ssa.value_type(x) != ssa.value_type(y) {
                    return false;
                }
                let (lin, rin) = (block_of(ssa, x) == Some(lb), block_of(ssa, y) == Some(rb));
                if lin != rin {
                    return false;
                }
                if !lin {
                    if !valid_successor_arg(lb, x) || !valid_successor_arg(rb, y) {
                        return false;
                    }
                    mismatched.push((i, k));
                    continue;
                }
                if self.leader.order_of(ssa, x) != data.order_of(ssa, y) {
                    return false;
                }
            }
            // 结果在块外有使用的不能合并：合并后的 op 既不是这个也不是那个
            if ssa.results(r).iter().any(|&v| used_outside(ssa, v, rb)) || ssa.results(l).iter().any(|&v| used_outside(ssa, v, lb)) {
                return false;
            }
        }
        self.operands.extend(mismatched);
        if !self.blocks.contains(&rb) {
            self.blocks.push(rb);
        }
        true
    }

    fn merge(self, ssa: &mut SsaCfg<'_>, branch: &BranchTable) -> bool {
        if self.blocks.is_empty() {
            return false;
        }
        let leader = self.leader.block;
        if !self.operands.is_empty() {
            // 各块的前驱都要能改操作数
            let able = |b: BlockId| ssa.preds(b).iter().all(|u| branch.is_branch(ssa, u.op));
            if !able(leader) || !self.blocks.iter().all(|&b| able(b)) {
                return false;
            }
            let all: Vec<BlockId> = core::iter::once(leader).chain(self.blocks.iter().copied()).collect();
            let ops: Vec<Vec<OpId>> = all.iter().map(|&b| ssa.block_ops(b).collect()).collect();
            let mut new_args: Vec<Vec<ValueId>> = vec![Vec::with_capacity(self.operands.len()); all.len()];
            let old = ssa.args(leader).len();
            for &(i, k) in &self.operands {
                for (c, block_ops) in ops.iter().enumerate() {
                    let v = ssa.operand(block_ops[i], k);
                    new_args[c].push(v);
                    if c == 0 {
                        let ty = ssa.value_type(v).clone();
                        let loc = ssa.value_loc(v).cloned();
                        let a = ssa.add_arg(leader, ty, loc);
                        ssa.set_operand(block_ops[i], k, a);
                    }
                }
            }
            let new_args = prune_redundant_arguments(ssa, new_args, old, leader);
            for (c, &b) in all.iter().enumerate() {
                for u in ssa.preds(b).to_vec() {
                    let i = u.index as usize;
                    if let Some(mut vs) = branch.operands(ssa, u.op, i) {
                        vs.extend_from_slice(&new_args[c]);
                        branch.set_operands(ssa, u.op, i, vs);
                    }
                }
            }
        }
        for &b in &self.blocks {
            ssa.replace_all_block_uses(b, leader);
            ssa.erase_block(b);
        }
        true
    }
}

/// 去掉新参数里各前驱都重复的：如各表都是 `[x, y, z, x]` 式，第 4 个改用第 1 个（MLIR 的 `pruneRedundantArguments`，
/// 只和每个值在第一张表里第一次出现的位置比）
fn prune_redundant_arguments(ssa: &mut SsaCfg<'_>, lists: Vec<Vec<ValueId>>, old: usize, block: BlockId) -> Vec<Vec<ValueId>> {
    let Some(first) = lists.first() else { return lists };
    let n = first.len();
    let mut first_at: IdMap<ValueId, usize> = IdMap::default();
    for (j, &v) in first.iter().enumerate() {
        first_at.entry(v).or_insert(j);
    }
    let mut replace: HashMap<usize, usize> = HashMap::new();
    for j in 0..n {
        let k = first_at[&first[j]];
        if k != j && lists[1..].iter().all(|l| l[k] == l[j]) {
            replace.insert(j, k);
        }
    }
    let pruned: Vec<Vec<ValueId>> = lists.iter().map(|l| (0..n).filter(|j| !replace.contains_key(j)).map(|j| l[j]).collect()).collect();
    let mut erase: Vec<usize> = Vec::new();
    for j in 0..n {
        if let Some(&k) = replace.get(&j) {
            let (from, to) = (ssa.args(block)[old + j], ssa.args(block)[old + k]);
            ssa.replace_all_uses(from, to);
            erase.push(old + j);
        }
    }
    for &i in erase.iter().rev() {
        ssa.erase_arg(block, i);
    }
    pruned
}
