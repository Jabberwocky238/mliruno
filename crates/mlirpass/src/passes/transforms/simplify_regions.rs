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

use mlircontext::Def;
use std::collections::{BTreeSet, HashMap, HashSet};

use mlircontext::{BlockId, Context, IdMap, IdSet, OpId, RegionId, ValueId};
use mlircontext::StaticSingleAssignment;
use mlirformat::Dialects;
use smallvec::SmallVec;

use crate::analysis::{ops_equivalent, post_order, BlockNumbering, RegionLive};
use crate::{Behaviors, BranchTable};

/// 区域化简做到哪一步（MLIR 的 `GreedySimplifyRegionLevel`，不含 `Disabled`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RegionSimplify {
    /// 删不可达块、区域 DCE（mlir-opt `--canonicalize` 的默认）
    #[default]
    Normal,
    /// 再加上合并相同块、删冗余块参数（`region-simplify=aggressive`）
    Aggressive,
    /// 不做区域化简（`region-simplify=disabled`，同 `GreedySimplifyRegionLevel::Disabled`）
    Disabled,
}

pub(super) struct Simplifier<'p> {
    pub(super) ctx: &'p Context,
    pub(super) dialects: &'p Dialects,
    pub(super) behaviors: &'p Behaviors,
    /// 不进入这些 op 的 region（已各自化简到不动点的隔离 op）
    pub(super) skip: &'p IdSet<OpId>,
}

/// 块的终结符的后继
fn successors(ssa: &StaticSingleAssignment<'_>, b: BlockId) -> Vec<BlockId> {
    ssa.block(b).last_op().map(|t| ssa.op(t).successors().to_vec()).unwrap_or_default()
}

/// op 的各 region（`skip` 中的 op 不进入）
fn nested(ssa: &StaticSingleAssignment<'_>, o: OpId, skip: &IdSet<OpId>) -> Vec<RegionId> {
    if skip.contains(&o) {
        return Vec::new();
    }
    ssa.op(o).regions().to_vec()
}

/// 值有不直接在块 `b` 里的使用者（嵌在 `b` 里 op 的 region 中的也算；同 MLIR 的 `isUsedOutsideOfBlock`）
fn used_outside(ssa: &StaticSingleAssignment<'_>, v: ValueId, b: BlockId) -> bool {
    ssa.value(v).uses().iter().any(|u| ssa.op(u.op).parent_block() != Some(b))
}

/// 加入（已在就不加），同 `SetVector::insert`
fn insert(work: &mut Vec<RegionId>, r: RegionId) {
    if !work.contains(&r) {
        work.push(r);
    }
}

/// 块 `b` 里各 op 的 region 放进 `work`（`skip` 中的 op 不进入）
fn push_nested(ssa: &StaticSingleAssignment<'_>, b: BlockId, skip: &IdSet<OpId>, work: &mut Vec<RegionId>) {
    for o in ssa.block(b).ops() {
        let rs = ssa.op(o).regions();
        if !rs.is_empty() && !skip.contains(&o) {
            work.extend_from_slice(rs);
        }
    }
}

/// 删不可达块；删了返回 `true`
pub(super) fn erase_unreachable_blocks(ssa: &mut StaticSingleAssignment<'_>, regions: &[RegionId], skip: &IdSet<OpId>) -> bool {
    let mut work = regions.to_vec();
    let mut erased = false;
    while let Some(r) = work.pop() {
        let blocks = ssa.region(r).blocks().to_vec();
        let Some(&entry) = blocks.first() else { continue };
        if blocks.len() == 1 {
            push_nested(ssa, entry, skip, &mut work);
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
            push_nested(ssa, b, skip, &mut work);
        }
        if !dead.is_empty() {
            ssa.erase_blocks(&dead);
            erased = true;
        }
    }
    erased
}

impl Simplifier<'_> {
    /// 一次完整的区域化简（删不可达块、区域 DCE，`merge` 时再合并相同块、删冗余块参数）；有改动返回 `true`
    pub(super) fn simplify(&self, ssa: &mut StaticSingleAssignment<'_>, regions: &[RegionId], merge: bool) -> bool {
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
    fn region_dce(&self, ssa: &mut StaticSingleAssignment<'_>, regions: &[RegionId]) -> bool {
        let live = RegionLive::solve(self.ctx, self.dialects, self.behaviors, self.skip, ssa, regions);
        let mut dead = Vec::new();
        let mut visited = Vec::new();
        for &r in regions {
            self.collect_dead(ssa, r, &live, &mut dead, &mut visited);
        }
        ssa.erase_ops(&dead);
        // 入口块的参数与外面的 op 另有约定，不删
        for (r, blocks) in visited {
            let entry = ssa.region(r).blocks().first().copied();
            for b in blocks {
                if Some(b) == entry {
                    continue;
                }
                let args = ssa.block(b).args().to_vec();
                for (i, a) in args.into_iter().enumerate().rev() {
                    if !live.has(ssa, a) {
                        ssa.block_mut(b).erase_arg(i);
                    }
                }
            }
        }
        !dead.is_empty()
    }

    /// 收集 region `r` 里死的 op（活的 op 往里递归），并删掉前驱传给死块参数的操作数
    fn collect_dead(&self, ssa: &mut StaticSingleAssignment<'_>, r: RegionId, live: &RegionLive, dead: &mut Vec<OpId>, visited: &mut Vec<(RegionId, SmallVec<[BlockId; 2]>)>) {
        let Some(&entry) = ssa.region(r).blocks().first() else { return };
        let single = ssa.region(r).blocks().len() == 1;
        let order = post_order(ssa, entry);
        for &b in &order {
            if !single && let Some(t) = ssa.block(b).last_op() {
                self.erase_successor_operands(ssa, t, live);
            }
            let mut at = ssa.block(b).last_op();
            while let Some(o) = at {
                if !live.ops.contains(&o) {
                    dead.push(o);
                } else if !self.skip.contains(&o) {
                    for k in 0..ssa.op(o).regions().len() {
                        let nr = ssa.op(o).regions()[k];
                        self.collect_dead(ssa, nr, live, dead, visited);
                    }
                }
                at = ssa.op(o).prev();
            }
        }
        // 只有入口块时没有可删的块参数（入口块的不删），不必记
        if order.len() > 1 {
            visited.push((r, order));
        }
    }

    fn erase_successor_operands(&self, ssa: &mut StaticSingleAssignment<'_>, t: OpId, live: &RegionLive) {
        if !self.behaviors.branch().is_branch(ssa, t) {
            return;
        }
        let succs = ssa.op(t).successors().to_vec();
        for (i, &s) in succs.iter().enumerate().rev() {
            let Some(vs) = self.behaviors.branch().operands(ssa, t, i) else { continue };
            let args = ssa.block(s).args();
            let kept: Vec<ValueId> = vs.iter().enumerate().filter(|&(k, _)| args.get(k).is_none_or(|&a| live.has(ssa, a))).map(|(_, &v)| v).collect();
            if kept.len() != vs.len() {
                self.behaviors.branch().set_operands(ssa, t, i, kept);
            }
        }
    }

    // ---- 合并相同块 ----

    fn merge_identical_blocks(&self, ssa: &mut StaticSingleAssignment<'_>, regions: &[RegionId]) -> bool {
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
            for b in ssa.region(r).blocks().to_vec() {
                for o in ssa.block(b).ops().collect::<Vec<_>>() {
                    for nr in nested(ssa, o, self.skip) {
                        insert(&mut work, nr);
                    }
                }
            }
        }
        any
    }

    fn merge_region(&self, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) -> bool {
        let blocks = ssa.region(r).blocks().to_vec();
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
                let has_region = ssa.block(b).ops().any(|o| ssa.op(o).regions().iter().any(|&nr| !ssa.region(nr).blocks().is_empty()));
                if has_region || ssa.block(b).args().iter().any(|&a| used_outside(ssa, a, b)) {
                    continue;
                }
                // 展开（SPEC 12.22）：落地块（以 llvm.landingpad 开头）与 invoke 的去向都只能有那一条入边，不合并
                let landing = ssa.block(b).first_op().is_some_and(|o| ssa.op(o).is::<mlirformat::dialects::llvm::LandingpadOp>());
                if landing || ssa.block(b).preds().iter().any(|u| ssa.op(u.op).is::<mlirformat::dialects::llvm::InvokeOp>()) {
                    continue;
                }
                let data = BlockNumbering::new(ssa, b);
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

    fn drop_redundant_arguments(&self, ssa: &mut StaticSingleAssignment<'_>, regions: &[RegionId]) -> bool {
        let mut work: Vec<RegionId> = Vec::new();
        for &r in regions {
            insert(&mut work, r);
        }
        let mut any = false;
        while let Some(r) = work.pop() {
            for b in ssa.region(r).blocks().to_vec() {
                any |= self.drop_block_arguments(ssa, b);
                for o in ssa.block(b).ops().collect::<Vec<_>>() {
                    for nr in nested(ssa, o, self.skip) {
                        insert(&mut work, nr);
                    }
                }
            }
        }
        any
    }

    fn drop_block_arguments(&self, ssa: &mut StaticSingleAssignment<'_>, b: BlockId) -> bool {
        let preds = ssa.block(b).preds().to_vec();
        let args = ssa.block(b).args().to_vec();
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
                ssa.value_mut(a).replace_all_uses(c);
            }
        }
        for &i in erase.iter().rev() {
            ssa.block_mut(b).erase_arg(i);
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

/// 要并进同一个块的一组块（MLIR 的 `BlockMergeCluster`）
struct Cluster {
    leader: BlockNumbering,
    blocks: Vec<BlockId>,
    /// 要换成新块参数的操作数：（op 在块里的序号，操作数序号）
    operands: BTreeSet<(usize, usize)>,
}

impl Cluster {
    fn new(leader: BlockNumbering) -> Self {
        Self {
            leader,
            blocks: Vec::new(),
            operands: BTreeSet::new(),
        }
    }

    /// 块 `data` 与领头块相同就加进来
    fn add(&mut self, ssa: &StaticSingleAssignment<'_>, data: &BlockNumbering) -> bool {
        let (lb, rb) = (self.leader.block, data.block);
        let types = |b: BlockId| ssa.block(b).args().iter().map(|&a| ssa.value(a).ty().clone()).collect::<Vec<_>>();
        if types(lb) != types(rb) {
            return false;
        }
        let lops: Vec<OpId> = ssa.block(lb).ops().collect();
        let rops: Vec<OpId> = ssa.block(rb).ops().collect();
        if lops.len() != rops.len() {
            return false;
        }
        // 来自块外、而且是某个直接前驱终结符的结果：它不支配合并后的块，不能当作后继操作数传进来
        let valid_successor_arg = |b: BlockId, v: ValueId| {
            let Some(d) = ssa.value(v).defining_op() else { return true };
            let Some(p) = ssa.op(d).parent_block() else { return true };
            if ssa.block(p).last_op() != Some(d) {
                return true;
            }
            !ssa.block(b).preds().iter().any(|u| ssa.op(u.op).parent_block() == Some(p))
        };
        let mut mismatched = Vec::new();
        for (i, (&l, &r)) in lops.iter().zip(&rops).enumerate() {
            if !ops_equivalent(ssa, l, r) {
                return false;
            }
            for (k, (&x, &y)) in ssa.op(l).operands().iter().zip(ssa.op(r).operands()).enumerate() {
                if x == y {
                    continue;
                }
                if ssa.value(x).ty() != ssa.value(y).ty() {
                    return false;
                }
                let (lin, rin) = (ssa.value(x).block() == Some(lb), ssa.value(y).block() == Some(rb));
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
            if ssa.op(r).results().iter().any(|&v| used_outside(ssa, v, rb)) || ssa.op(l).results().iter().any(|&v| used_outside(ssa, v, lb)) {
                return false;
            }
        }
        self.operands.extend(mismatched);
        if !self.blocks.contains(&rb) {
            self.blocks.push(rb);
        }
        true
    }

    fn merge(self, ssa: &mut StaticSingleAssignment<'_>, branch: &BranchTable) -> bool {
        if self.blocks.is_empty() {
            return false;
        }
        let leader = self.leader.block;
        if !self.operands.is_empty() {
            // 各块的前驱都要能改操作数
            let able = |b: BlockId| ssa.block(b).preds().iter().all(|u| branch.is_branch(ssa, u.op));
            if !able(leader) || !self.blocks.iter().all(|&b| able(b)) {
                return false;
            }
            let all: Vec<BlockId> = core::iter::once(leader).chain(self.blocks.iter().copied()).collect();
            let ops: Vec<Vec<OpId>> = all.iter().map(|&b| ssa.block(b).ops().collect()).collect();
            let mut new_args: Vec<Vec<ValueId>> = vec![Vec::with_capacity(self.operands.len()); all.len()];
            let old = ssa.block(leader).args().len();
            for &(i, k) in &self.operands {
                for (c, block_ops) in ops.iter().enumerate() {
                    let v = ssa.op(block_ops[i]).operands()[k];
                    new_args[c].push(v);
                    if c == 0 {
                        let ty = ssa.value(v).ty();
                        let loc = match ssa.value(v).def() {
                            Def::Result(o, _) => ssa.op(o).data().loc(),
                            Def::Arg(b, i) => ssa.block(b).arg_loc(i as usize),
                            Def::Forward(_) => None,
                        };
                        let a = ssa.block_mut(leader).add_arg(ty, loc);
                        ssa.op_mut(block_ops[i]).set_operand(k, a);
                    }
                }
            }
            let new_args = prune_redundant_arguments(ssa, new_args, old, leader);
            for (c, &b) in all.iter().enumerate() {
                for u in ssa.block(b).preds().to_vec() {
                    let i = u.index as usize;
                    if let Some(mut vs) = branch.operands(ssa, u.op, i) {
                        vs.extend_from_slice(&new_args[c]);
                        branch.set_operands(ssa, u.op, i, vs);
                    }
                }
            }
        }
        for &b in &self.blocks {
            ssa.block_mut(b).replace_all_uses(leader);
            ssa.block_mut(b).erase();
        }
        true
    }
}

/// 去掉新参数里各前驱都重复的：如各表都是 `[x, y, z, x]` 式，第 4 个改用第 1 个（MLIR 的 `pruneRedundantArguments`，
/// 只和每个值在第一张表里第一次出现的位置比）
fn prune_redundant_arguments(ssa: &mut StaticSingleAssignment<'_>, lists: Vec<Vec<ValueId>>, old: usize, block: BlockId) -> Vec<Vec<ValueId>> {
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
            let (from, to) = (ssa.block(block).args()[old + j], ssa.block(block).args()[old + k]);
            ssa.value_mut(from).replace_all_uses(to);
            erase.push(old + j);
        }
    }
    for &i in erase.iter().rev() {
        ssa.block_mut(block).erase_arg(i);
    }
    pruned
}
