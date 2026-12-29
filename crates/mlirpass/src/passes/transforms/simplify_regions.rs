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
use mlirformat::{Def, Dialects, SsaCfg};
use smallvec::{SmallVec, smallvec};

use crate::behaviors::MemEffects;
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
fn successors(ssa: &SsaCfg<'_>, b: BlockId) -> Vec<BlockId> {
    ssa.block(b).last_op().map(|t| ssa.op(t).successors().to_vec()).unwrap_or_default()
}

/// op 的各 region（`skip` 中的 op 不进入）
fn nested(ssa: &SsaCfg<'_>, o: OpId, skip: &IdSet<OpId>) -> Vec<RegionId> {
    if skip.contains(&o) {
        return Vec::new();
    }
    ssa.op(o).regions().to_vec()
}

/// 从 `entry` 出发的 CFG 后序（后继按顺序先走第一个；同 `llvm::post_order`）。多数 region 只有一个块，不分配
fn post_order(ssa: &SsaCfg<'_>, entry: BlockId) -> SmallVec<[BlockId; 2]> {
    // 各块的后继取一次、放在栈里（原来每看一个后继都重取块与末尾 op 的节点）
    let succs = |b: BlockId| -> &[BlockId] { ssa.block(b).last_op().map_or(&[], |t| ssa.op(t).successors()) };
    let first = succs(entry);
    if first.is_empty() {
        return smallvec![entry];
    }
    let mut seen = IdSet::from_iter([entry]);
    let mut out = SmallVec::new();
    let mut stack = vec![(entry, 0usize, first)];
    while let Some(&mut (b, ref mut i, ss)) = stack.last_mut() {
        if let Some(&s) = ss.get(*i) {
            *i += 1;
            if seen.insert(s) {
                stack.push((s, 0, succs(s)));
            }
        } else {
            out.push(b);
            stack.pop();
        }
    }
    out
}

/// 值有不直接在块 `b` 里的使用者（嵌在 `b` 里 op 的 region 中的也算；同 MLIR 的 `isUsedOutsideOfBlock`）
fn used_outside(ssa: &SsaCfg<'_>, v: ValueId, b: BlockId) -> bool {
    ssa.value(v).uses().iter().any(|u| ssa.op(u.op).parent_block() != Some(b))
}

/// 加入（已在就不加），同 `SetVector::insert`
fn insert(work: &mut Vec<RegionId>, r: RegionId) {
    if !work.contains(&r) {
        work.push(r);
    }
}

/// 块 `b` 里各 op 的 region 放进 `work`（`skip` 中的 op 不进入）
fn push_nested(ssa: &SsaCfg<'_>, b: BlockId, skip: &IdSet<OpId>, work: &mut Vec<RegionId>) {
    for (o, d) in ssa.block(b).op_data() {
        let rs = d.regions();
        if !rs.is_empty() && !skip.contains(&o) {
            work.extend_from_slice(rs);
        }
    }
}

/// 删不可达块；删了返回 `true`
pub(super) fn erase_unreachable_blocks(ssa: &mut SsaCfg<'_>, regions: &[RegionId], skip: &IdSet<OpId>) -> bool {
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

/// 已证明活着的值与 op（结果按 op 算）
#[derive(Default)]
struct Live {
    values: IdSet<ValueId>,
    ops: IdSet<OpId>,
}

impl Live {
    fn has(&self, ssa: &SsaCfg<'_>, v: ValueId) -> bool {
        match ssa.value(v).def() {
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
        let live = self.liveness(ssa, regions);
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

    /// 活性（同 MLIR `runRegionDCE` 的 `propagateLiveness`，求同一个最小不动点）：先假定一切都死；终结符、有副作用的 op 活；
    /// 活 op 的操作数活（结果活即定义它的 op 活）；分支传给后继的操作数，只在对应的块参数活时才算；不知道传什么的终结符的
    /// 后继块参数都活。只看各 region 从入口走得到的块（不进 `skip` 里 op 的 region）。
    /// 编译速度：原来整遍扫各 region、直到一遍下来没有新活的为止，遍数随沿回边往回传的深度涨，每遍每个 op 都再看一次；
    /// 这里用工作表，每个 op / 值只在变活时处理一次。规则单调，最小不动点唯一，活性与原来一样
    fn liveness(&self, ssa: &SsaCfg<'_>, regions: &[RegionId]) -> Live {
        let mut live = Live::default();
        // 块参数 → 前驱分支传给它的值（块参数活了，这些值才算被活着用到）
        let mut incoming: HashMap<ValueId, Vec<ValueId>> = HashMap::new();
        let mut work: Vec<OpId> = Vec::new();
        // 活的值：结果则定义它的 op 入表；块参数则记下并把传给它的值也标活
        fn mark(ssa: &SsaCfg<'_>, live: &mut Live, incoming: &HashMap<ValueId, Vec<ValueId>>, work: &mut Vec<OpId>, v: ValueId) {
            // 多数值是 op 的结果，一步就完：先看 `v` 自己，要顺着块参数往回走时才用栈（空 `Vec` 不分配；次序同原来先压 `v` 再弹）
            let mut stack: Vec<ValueId> = Vec::new();
            let mut first = Some(v);
            while let Some(v) = first.take().or_else(|| stack.pop()) {
                match ssa.value(v).def() {
                    Def::Result(o, _) => {
                        if live.ops.insert(o) {
                            work.push(o);
                        }
                    }
                    _ => {
                        if live.values.insert(v) {
                            stack.extend(incoming.get(&v).into_iter().flatten().copied());
                        }
                    }
                }
            }
        }
        // 一遍：登记要看的 op，定下一开始就活的，记下分支往后继传的值
        let mut initial: Vec<ValueId> = Vec::new();
        let mut regions_todo: Vec<RegionId> = regions.to_vec();
        while let Some(r) = regions_todo.pop() {
            let Some(&entry) = ssa.region(r).blocks().first() else { continue };
            for b in post_order(ssa, entry) {
                for (o, d) in ssa.block(b).op_data() {
                    if !self.skip.contains(&o) {
                        regions_todo.extend(d.regions().iter().copied());
                    }
                    if self.ctx.has_trait(d, Traits::IS_TERMINATOR) {
                        live.ops.insert(o);
                        let operands = d.operands();
                        let branch = self.behaviors.branch();
                        let passed = if branch.is_branch(ssa, o) { branch.all_operands(ssa, o) } else { None };
                        match passed {
                            // 分支：传给后继的那几处等块参数活了再算，其余用处现在就活
                            Some(all_vs) => {
                                let mut via: HashMap<ValueId, usize> = HashMap::new();
                                for (&s, vs) in d.successors().iter().zip(&all_vs) {
                                    let args = ssa.block(s).args();
                                    for (k, &x) in vs.iter().enumerate() {
                                        if let Some(&a) = args.get(k) {
                                            *via.entry(x).or_default() += 1;
                                            incoming.entry(a).or_default().push(x);
                                        }
                                    }
                                }
                                for &x in operands {
                                    let n = operands.iter().filter(|&&y| y == x).count();
                                    if n > via.get(&x).copied().unwrap_or(0) {
                                        initial.push(x);
                                    }
                                }
                            }
                            None => {
                                initial.extend(operands.iter().copied());
                                // 不知道传给后继什么（不是分支）：后继的块参数都活
                                if !branch.is_branch(ssa, o) {
                                    for &s in d.successors() {
                                        initial.extend(ssa.block(s).args().iter().copied());
                                    }
                                }
                            }
                        }
                    } else if !self.dialects.would_be_trivially_dead(self.ctx, ssa, o) {
                        live.ops.insert(o);
                        work.push(o);
                    }
                }
            }
        }
        for v in initial {
            mark(ssa, &mut live, &incoming, &mut work, v);
        }
        // 活 op 的操作数都活（终结符的操作数上面已按规则处理过，不进表）
        while let Some(o) = work.pop() {
            if self.ctx.has_trait(ssa.op(o).data(), Traits::IS_TERMINATOR) {
                continue;
            }
            for &v in ssa.op(o).operands() {
                mark(ssa, &mut live, &incoming, &mut work, v);
            }
        }
        live
    }

    /// 收集 region `r` 里死的 op（活的 op 往里递归），并删掉前驱传给死块参数的操作数
    fn collect_dead(&self, ssa: &mut SsaCfg<'_>, r: RegionId, live: &Live, dead: &mut Vec<OpId>, visited: &mut Vec<(RegionId, SmallVec<[BlockId; 2]>)>) {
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

    fn erase_successor_operands(&self, ssa: &mut SsaCfg<'_>, t: OpId, live: &Live) {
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

    fn merge_region(&self, ssa: &mut SsaCfg<'_>, r: RegionId) -> bool {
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

    fn drop_block_arguments(&self, ssa: &mut SsaCfg<'_>, b: BlockId) -> bool {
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

/// 比较两块是否相同所需的数据（MLIR 的 `BlockEquivalenceData`）
struct Equivalence {
    block: BlockId,
    /// 有结果的 op → 它第一个结果的序号（块参数在前）
    order: IdMap<OpId, usize>,
}

impl Equivalence {
    fn new(ssa: &SsaCfg<'_>, block: BlockId) -> Self {
        let mut at = ssa.block(block).args().len();
        let mut order = IdMap::default();
        for (o, d) in ssa.block(block).op_data() {
            let n = d.results().len();
            if n > 0 {
                order.insert(o, at);
                at += n;
            }
        }
        Self { block, order }
    }

    fn order_of(&self, ssa: &SsaCfg<'_>, v: ValueId) -> Option<usize> {
        match ssa.value(v).def() {
            Def::Arg(_, i) => Some(i as usize),
            Def::Result(o, k) => Some(self.order.get(&o)? + k as usize),
            Def::Forward => None,
        }
    }
}

/// 不看操作数的值，两个 op 等价（MLIR `OperationEquivalence::isEquivalentTo` 配 `ignoreValueEquivalence`、
/// 忽略位置）
fn equivalent(ssa: &SsaCfg<'_>, l: OpId, r: OpId) -> bool {
    let (a, b) = (ssa.op(l).data(), ssa.op(r).data());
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
    if a.operands().iter().zip(b.operands()).any(|(&x, &y)| x != y && ssa.value(x).ty_id() != ssa.value(y).ty_id()) {
        return false;
    }
    a.results().iter().zip(b.results()).all(|(&x, &y)| ssa.value(x).ty_id() == ssa.value(y).ty_id())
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
            if !equivalent(ssa, l, r) {
                return false;
            }
            for (k, (&x, &y)) in ssa.op(l).operands().iter().zip(ssa.op(r).operands()).enumerate() {
                if x == y {
                    continue;
                }
                if ssa.value(x).ty_id() != ssa.value(y).ty_id() {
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

    fn merge(self, ssa: &mut SsaCfg<'_>, branch: &BranchTable) -> bool {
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
                    let v = ssa.op(block_ops[i]).operand(k);
                    new_args[c].push(v);
                    if c == 0 {
                        let ty = ssa.value(v).ty_id();
                        let loc = ssa.value(v).loc().cloned();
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
