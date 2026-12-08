//! 原地分析（上游 `OneShotAnalysis.cpp`）：逐个张量操作数决定能否原地缓冲化——原地会不会写到只读缓冲区、
//! 会不会造成先写后读（RaW）冲突——结果记进 [`OneShotState`]。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, OpId, RegionId, Traits, ValueId};
use mlirformat::{Def, SsaCfg};

use super::super::dominance::Dominators;
use super::OneShotBufferize;
use crate::{BufferAnalysis, Heuristic, OneShotState, Traversal};

/// 一次原地分析
pub(super) struct Analyzer<'r, 'a> {
    ssa: &'r SsaCfg<'a>,
    pass: &'r OneShotBufferize,
    ctx: &'r Context,
    state: OneShotState,
}

impl<'r, 'a> Analyzer<'r, 'a> {
    pub(super) fn new(ssa: &'r SsaCfg<'a>, pass: &'r OneShotBufferize, ctx: &'r Context) -> Self {
        Self { ssa, pass, ctx, state: OneShotState::new() }
    }

    /// 接着已有的分析结果分析（缓冲化函数边界时逐个函数分析）
    pub(super) fn with_state(mut self, state: OneShotState) -> Self {
        self.state = state;
        self
    }

    fn a(&self) -> BufferAnalysis<'_, 'a> {
        BufferAnalysis::new(self.ssa, &self.pass.options, &self.pass.table, &self.pass.behaviors).with_state(&self.state)
    }

    pub(super) fn into_state(self) -> OneShotState {
        self.state
    }

    /// 上游 `bufferization::analyzeOp`：先把必须原地的定下，检查前提，再逐 op 分析、求等价类、找内容未定义的使用
    pub(super) fn run(&mut self, root: OpId) -> Result<(), String> {
        let all = self.ssa.op(root).preorder().collect::<Vec<_>>();
        for &o in &all {
            let n = self.ssa.op(o).operands().len();
            for i in 0..n {
                let a = self.a();
                if a.handler(o).is_none() || !BufferAnalysis::is_tensor(self.ssa.value(self.ssa.op(o).operand(i)).ty()) || !a.must_in_place(o, i) {
                    continue;
                }
                self.set_in_place(o, i);
            }
        }
        self.check_assumptions(&all)?;
        let ops = self.order(root);
        for o in ops {
            for i in 0..self.ssa.op(o).operands().len() {
                if !BufferAnalysis::is_tensor(self.ssa.value(self.ssa.op(o).operand(i)).ty()) {
                    continue;
                }
                let conflict = self.write_to_non_writable(o, i, false) || self.raw_conflict(o, i, false);
                if !conflict {
                    self.set_in_place(o, i);
                }
            }
        }
        self.equivalence(root);
        self.gather_undefined(&all);
        // 上游 `verifyAnalysis`：别名、等价都定下后，各 op 检查自己的前提
        let a = self.a();
        for &o in &all {
            if let Some(h) = a.handler(o) {
                h.verify_analysis(&a, o)?;
            }
        }
        Ok(())
    }

    fn set_in_place(&mut self, op: OpId, i: usize) {
        let aliases: Vec<ValueId> = self.a().aliases(op, i).iter().map(|x| x.value).collect();
        let v = self.ssa.op(op).operand(i);
        self.state.set_in_place(op, i, v, &aliases);
    }

    /// 分析顺序（上游 `analyzeOp` 的启发式）
    fn order(&self, root: OpId) -> Vec<OpId> {
        let a = self.a();
        let post: Vec<OpId> = self.ssa.op(root).postorder();
        match self.pass.options.heuristic {
            Heuristic::BottomUpFromTerminators => self.bottom_up_from_terminators(root),
            Heuristic::TopDown => post.into_iter().filter(|&o| a.tensor_semantics(o)).collect(),
            Heuristic::BottomUp => post.into_iter().rev().filter(|&o| a.tensor_semantics(o)).collect(),
            Heuristic::Fuzzer => {
                // 上游用 mt19937 打乱；这里用 splitmix64 做 Fisher-Yates，只求顺序随种子变化
                let mut ops: Vec<OpId> = post.into_iter().rev().filter(|&o| a.tensor_semantics(o)).collect();
                let mut x = self.pass.options.fuzzer_seed;
                for i in (1..ops.len()).rev() {
                    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
                    let mut z = x;
                    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                    z ^= z >> 31;
                    ops.swap(i, (z % (i as u64 + 1)) as usize);
                }
                ops
            }
        }
    }

    /// 上游 `bottomUpFromTerminatorsHeuristic`：先从 region 终结符的张量操作数沿别名操作数往上找到的 op，再其余（后序倒过来）
    fn bottom_up_from_terminators(&self, root: OpId) -> Vec<OpId> {
        let a = self.a();
        let table = self.pass.behaviors.region();
        let mut seen: Vec<OpId> = Vec::new();
        for term in self.ssa.op(root).postorder() {
            if !table.is_terminator(self.ssa, term) || seen.contains(&term) {
                continue;
            }
            seen.push(term);
            let region = self.region_of(term);
            let mut work: Vec<ValueId> = self.ssa.op(term).operands().iter().copied().filter(|&v| BufferAnalysis::is_tensor(self.ssa.value(v).ty()) && matches!(self.ssa.value(v).def(), Def::Result(..))).collect();
            while let Some(v) = work.pop() {
                let Def::Result(d, _) = self.ssa.value(v).def() else { continue };
                if seen.contains(&d) {
                    continue;
                }
                seen.push(d);
                if !self.ancestor_in_region(d, region) {
                    continue;
                }
                for x in a.aliasing_operands(v) {
                    let w = self.ssa.op(x.op).operand(x.index);
                    if BufferAnalysis::is_tensor(self.ssa.value(w).ty()) && matches!(self.ssa.value(w).def(), Def::Result(..)) {
                        work.push(w);
                    }
                }
            }
        }
        let mut out = seen.clone();
        // 上游按反向迭代器的后序补上其余有张量语义的 op
        for o in self.reverse_postorder_children(root) {
            if !seen.contains(&o) && a.tensor_semantics(o) {
                out.push(o);
            }
        }
        out
    }

    /// 后序，但每个块里的 op、每个 region 里的块都倒着走（上游 `walk<PostOrder, ReverseIterator>`）
    fn reverse_postorder_children(&self, op: OpId) -> Vec<OpId> {
        let mut out = Vec::new();
        for &r in self.ssa.op(op).regions().iter().rev() {
            for &b in self.ssa.region(r).blocks().iter().rev() {
                let ops: Vec<OpId> = self.ssa.block(b).ops().collect();
                for &c in ops.iter().rev() {
                    out.extend(self.reverse_postorder_children(c));
                }
            }
        }
        out.push(op);
        out
    }

    /// 上游 `checkPreBufferizationAssumptions`
    fn check_assumptions(&mut self, all: &[OpId]) -> Result<(), String> {
        for &o in all {
            let a = self.a();
            if a.handler(o).is_none() {
                continue;
            }
            if let Some(t) = self.ssa.op(o).get::<mlirformat::dialects::bufferization::ToTensorOp>()
                && !t.restrict
                && self.ssa.value(self.ssa.op(o).result(0)).has_uses()
            {
                return Err(String::from("'bufferization.to_tensor' op to_tensor ops without `restrict` are not supported by One-Shot Analysis"));
            }
            for i in 0..self.ssa.op(o).operands().len() {
                if !BufferAnalysis::is_tensor(self.ssa.value(self.ssa.op(o).operand(i)).ty()) {
                    continue;
                }
                if self.raw_conflict(o, i, true) {
                    return Err(alloc::format!("'{}' op not bufferizable under the given constraints: cannot avoid RaW conflict", self.ssa.op(o).name()));
                }
                if self.state.in_place(o, i) && self.write_to_non_writable(o, i, true) {
                    return Err(alloc::format!("'{}' op not bufferizable under the given constraints: would write to read-only buffer", self.ssa.op(o).name()));
                }
            }
        }
        Ok(())
    }

    /// 别名集合里各值被读的使用（上游 `getAliasingReads`）
    fn aliasing_reads(&self, root: ValueId, out: &mut Vec<(OpId, usize)>) {
        let a = self.a();
        for v in self.state.aliases_of(root) {
            for u in self.ssa.value(v).uses() {
                let (op, i) = (u.op, u.index as usize);
                let read = a.reads(op, i) || (!a.writes(op, i) && a.aliases(op, i).iter().any(|x| a.value_read(x.value)));
                if read && !out.contains(&(op, i)) {
                    out.push((op, i));
                }
            }
        }
    }

    /// 别名集合里各值原地被写的使用（上游 `getAliasingInplaceWrites`）
    fn aliasing_in_place_writes(&self, root: ValueId, out: &mut Vec<(OpId, usize)>) {
        let a = self.a();
        for v in self.state.aliases_of(root) {
            for u in self.ssa.value(v).uses() {
                let (op, i) = (u.op, u.index as usize);
                if a.writes(op, i) && self.state.in_place(op, i) && !out.contains(&(op, i)) {
                    out.push((op, i));
                }
            }
        }
    }

    /// 上游 `wouldCreateReadAfterWriteInterference`
    fn raw_conflict(&self, op: OpId, i: usize, consistency_only: bool) -> bool {
        let a = self.a();
        let (mut reads, mut writes) = (Vec::new(), Vec::new());
        let v = self.ssa.op(op).operand(i);
        self.aliasing_reads(v, &mut reads);
        self.aliasing_in_place_writes(v, &mut writes);
        for x in a.aliases(op, i) {
            self.aliasing_reads(x.value, &mut reads);
            self.aliasing_in_place_writes(x.value, &mut writes);
        }
        if !consistency_only && a.writes(op, i) && !writes.contains(&(op, i)) {
            writes.push((op, i));
        }
        self.interference(&reads, &writes)
    }

    /// 上游 `wouldCreateWriteToNonWritableBuffer`
    fn write_to_non_writable(&self, op: OpId, i: usize, consistency_only: bool) -> bool {
        let a = self.a();
        let v = self.ssa.op(op).operand(i);
        let aliases = a.aliases(op, i);
        let mut found = !consistency_only && a.writes(op, i);
        if !found {
            let mut writes = Vec::new();
            self.aliasing_in_place_writes(v, &mut writes);
            for x in &aliases {
                self.aliasing_in_place_writes(x.value, &mut writes);
            }
            found = !writes.is_empty();
        }
        if !found {
            return false;
        }
        let read_only = |root: ValueId| self.state.aliases_of(root).into_iter().any(|x| !a.writable(x));
        read_only(v) || aliases.iter().any(|x| read_only(x.value))
    }

    /// 上游 `hasReadAfterWriteInterference`
    fn interference(&self, reads: &[(OpId, usize)], writes: &[(OpId, usize)]) -> bool {
        let a = self.a();
        if self.pass.options.check_parallel_regions && !reads.is_empty() {
            for &w in writes {
                let defs = a.find_reverse(w, &|v| a.value_writes(v), Traversal::default(), None);
                let wr = self.region_of(w.0);
                for d in defs {
                    if self.parallel_region(self.value_region(d)) != self.parallel_region(wr) {
                        return true;
                    }
                }
            }
        }
        for &r in reads {
            let defs = a.definitions(r.0, r.1);
            if defs.is_empty() {
                continue;
            }
            for &w in writes {
                let (read_op, write_op) = (r.0, w.0);
                if self.can_use_dominance(r, w, &defs) {
                    if self.happens_before(read_op, write_op) || r == w || self.mutually_exclusive(read_op, write_op) {
                        continue;
                    }
                    if read_op == write_op
                        && a.handler(read_op).is_some_and(|h| h.elementwise(&a, read_op, &[r.1, w.1]))
                        && (self.equivalent_in_chain(r, self.ssa.op(w.0).operand(w.1)) || self.equivalent_in_chain(w, self.ssa.op(r.0).operand(r.1)))
                    {
                        continue;
                    }
                }
                if self.non_conflicting_subsets(r, w) {
                    continue;
                }
                if a.handler(read_op).is_some_and(|h| h.not_conflicting(&a, read_op, r, w)) {
                    continue;
                }
                if write_op != read_op && a.handler(write_op).is_some_and(|h| h.not_conflicting(&a, write_op, r, w)) {
                    continue;
                }
                for &d in &defs {
                    match self.ssa.value(d).def() {
                        Def::Result(def_op, _) => {
                            if self.happens_before(write_op, def_op) || self.proper_ancestor(def_op, write_op) {
                                continue;
                            }
                        }
                        Def::Arg(b, _) => {
                            if !self.ancestor_in_block(write_op, b) {
                                continue;
                            }
                        }
                        Def::Forward => continue,
                    }
                    let aliases = a.aliases(w.0, w.1);
                    if aliases.len() == 1 && aliases[0].value == d {
                        continue;
                    }
                    return true;
                }
            }
        }
        false
    }

    /// 上游 `matchesInsertDestination`：操作数 `start` 的值沿 use-def 链往上，所有叶子都是与 `insert` 插入处
    /// 同一子集的提取（提取的源与插入的目的等价）
    fn matches_insert_destination(&self, start: (OpId, usize), insert: OpId) -> bool {
        let a = self.a();
        let Some((_, dest)) = a.subset_insertion(insert) else { return false };
        let dest = self.ssa.op(insert).operand(dest);
        if a.whole_destination(insert) {
            let matching = |v: ValueId| matches!(self.ssa.value(v).def(), Def::Result(..)) && self.state.equivalent(dest, v);
            return a.find_reverse(start, &matching, Traversal::default(), None).into_iter().all(matching);
        }
        let Some(slice) = a.subset(insert) else { return false };
        let matching = |v: ValueId| {
            let Def::Result(x, _) = self.ssa.value(v).def() else { return false };
            let Some(src) = a.subset_extraction(x) else { return false };
            self.state.equivalent(dest, self.ssa.op(x).operand(src)) && a.subset(x).is_some_and(|s| s.same(&slice, self.ssa))
        };
        a.find_reverse(start, &matching, Traversal::default(), None).into_iter().all(matching)
    }

    /// 上游 `areNonConflictingSubsets`：读与写因子集关系不冲突
    fn non_conflicting_subsets(&self, r: (OpId, usize), w: (OpId, usize)) -> bool {
        let a = self.a();
        if let Some((src, dest)) = a.subset_insertion(r.0) {
            // 插入只读目的里没被覆盖的部分；写的正是被覆盖的那块
            if r.1 == dest && self.matches_insert_destination(w, r.0) {
                return true;
            }
            // 读的源正是插入要写的那块
            if r.1 == src && w == (r.0, dest) && self.matches_insert_destination(r, r.0) {
                return true;
            }
        }
        if let Some((src, dest)) = a.subset_insertion(w.0) {
            // 插入把同样的数据写回原处
            let read = self.ssa.op(r.0).operand(r.1);
            if w.1 == dest && self.state.equivalent(read, self.ssa.op(w.0).operand(src)) && self.matches_insert_destination((w.0, src), w.0) {
                return true;
            }
        }
        false
    }

    /// 上游 `hasEquivalentValueInReverseUseDefChain`
    fn equivalent_in_chain(&self, start: (OpId, usize), other: ValueId) -> bool {
        let cfg = Traversal { follow_equivalent_only: true, always_include_leaves: false, follow_same_type_or_casts_only: true, ..Traversal::default() };
        !self.a().find_reverse(start, &|v| v == other, cfg, None).is_empty()
    }

    /// 上游 `equivalenceAnalysis`
    fn equivalence(&mut self, root: OpId) {
        let ops: Vec<OpId> = self.ssa.op(root).postorder().into_iter().filter(|&o| self.ssa.op(o).results().iter().any(|&v| BufferAnalysis::is_tensor(self.ssa.value(v).ty()))).collect();
        for o in ops {
            if self.a().handler(o).is_none() {
                continue;
            }
            for &r in self.ssa.op(o).results() {
                if !BufferAnalysis::is_tensor(self.ssa.value(r).ty()) {
                    continue;
                }
                let aliases = self.a().aliasing_operands(r);
                let Some(first) = aliases.first().map(|x| self.ssa.op(x.op).operand(x.index)) else { continue };
                let mut all = true;
                let mut done = false;
                for x in &aliases {
                    let equiv = x.relation == crate::Relation::Equivalent;
                    let in_place = self.state.in_place(x.op, x.index);
                    let operand = self.ssa.op(x.op).operand(x.index);
                    if equiv && in_place && x.definite {
                        self.state.union_equivalent(r, operand);
                        done = true;
                        break;
                    }
                    if !equiv || !in_place || !self.state.equivalent(operand, first) {
                        all = false;
                    }
                }
                if !done && all && !self.a().allocation(r) {
                    self.state.union_equivalent(r, first);
                }
            }
        }
    }

    /// 上游 `gatherUndefinedTensorUses`：张量结果找不到写出来源时，它的全部使用内容未定义
    fn gather_undefined(&mut self, all: &[OpId]) {
        let mut out = Vec::new();
        {
            let a = self.a();
            for &o in all {
                if a.handler(o).is_none() {
                    continue;
                }
                for &r in self.ssa.op(o).results() {
                    if !BufferAnalysis::is_tensor(self.ssa.value(r).ty()) {
                        continue;
                    }
                    let uses = self.ssa.value(r).uses();
                    let Some(u) = uses.first() else { continue };
                    if a.definitions(u.op, u.index as usize).is_empty() {
                        out.extend(uses.iter().map(|u| (u.op, u.index as usize)));
                    }
                }
            }
        }
        for (o, i) in out {
            self.state.set_undefined(o, i);
        }
    }

    // ---- 结构查询 ----

    fn region_of(&self, op: OpId) -> Option<RegionId> {
        self.ssa.block(self.ssa.op(op).parent_block()?).parent()
    }

    /// 值所在的 region（结果：定义 op 所在；块参数：块所在）
    fn value_region(&self, v: ValueId) -> Option<RegionId> {
        match self.ssa.value(v).def() {
            Def::Result(o, _) => self.region_of(o),
            Def::Arg(b, _) => self.ssa.block(b).parent(),
            Def::Forward => None,
        }
    }

    /// region 的父 region
    fn parent_region(&self, r: RegionId) -> Option<RegionId> {
        self.region_of(self.ssa.region(r).parent()?)
    }

    /// region 在父 op 里的序号
    fn region_index(&self, r: RegionId) -> Option<(OpId, usize)> {
        let p = self.ssa.region(r).parent()?;
        Some((p, self.ssa.op(p).regions().iter().position(|&x| x == r)?))
    }

    fn is_repetitive(&self, r: RegionId) -> bool {
        self.region_index(r).is_some_and(|(p, i)| self.a().repetitive(p, i))
    }

    /// 包含 `r`（含自身）的最近的重复执行 region（上游 `getEnclosingRepetitiveRegion`）
    fn enclosing_repetitive(&self, mut r: Option<RegionId>) -> Option<RegionId> {
        while let Some(x) = r {
            if self.is_repetitive(x) {
                return Some(x);
            }
            r = self.parent_region(x);
        }
        None
    }

    /// 上游 `getParallelRegion`
    fn parallel_region(&self, mut r: Option<RegionId>) -> Option<RegionId> {
        while let Some(x) = r {
            if self.region_index(x).is_some_and(|(p, i)| self.a().parallel(p, i)) {
                return Some(x);
            }
            r = self.parent_region(x);
        }
        None
    }

    /// `anc` 是 `op` 的严格外层 op
    fn proper_ancestor(&self, anc: OpId, op: OpId) -> bool {
        self.ssa.op(op).ancestors().any(|p| p == anc)
    }

    fn ancestor_or_self(&self, anc: OpId, op: OpId) -> bool {
        anc == op || self.proper_ancestor(anc, op)
    }

    /// `op` 或它的某层外层 op 在 region `r` 里
    fn ancestor_in_region(&self, op: OpId, r: Option<RegionId>) -> bool {
        let Some(r) = r else { return false };
        self.region_ancestor(op, r).is_some()
    }

    /// `op` 自身或外层 op 中位于 region `r` 的那个
    fn region_ancestor(&self, op: OpId, r: RegionId) -> Option<OpId> {
        core::iter::once(op).chain(self.ssa.op(op).ancestors()).find(|&o| self.region_of(o) == Some(r))
    }

    /// `op` 自身或外层 op 在块 `b` 里
    fn ancestor_in_block(&self, op: OpId, b: BlockId) -> bool {
        core::iter::once(op).chain(self.ssa.op(op).ancestors()).any(|o| self.ssa.op(o).parent_block() == Some(b))
    }

    /// 块的后继
    fn succs(&self, b: BlockId) -> Vec<BlockId> {
        self.ssa.block(b).ops().last().map(|t| self.ssa.op(t).successors().to_vec()).unwrap_or_default()
    }

    /// 从 `from` 经后继能走到 `to`，不经过 `except`（上游 `Block::isReachable`）
    fn reachable(&self, from: BlockId, to: BlockId, except: Option<BlockId>) -> bool {
        if Some(to) == except {
            return false;
        }
        let mut seen = Vec::new();
        let mut work = self.succs(from);
        while let Some(b) = work.pop() {
            if Some(b) == except || seen.contains(&b) {
                continue;
            }
            if b == to {
                return true;
            }
            seen.push(b);
            work.extend(self.succs(b));
        }
        false
    }

    /// 块 `a` 支配块 `b`（同一 region）
    fn block_dominates(&self, a: BlockId, b: BlockId) -> bool {
        if a == b {
            return true;
        }
        let Some(r) = self.ssa.block(a).parent() else { return false };
        let blocks = self.ssa.region(r).blocks();
        let idx = |x: BlockId| blocks.iter().position(|&y| y == x);
        let (Some(ia), Some(ib)) = (idx(a), idx(b)) else { return false };
        let succs: Vec<Vec<usize>> = blocks.iter().map(|&x| self.succs(x).into_iter().filter_map(idx).collect()).collect();
        let dom = Dominators::new(&succs);
        let mut x = ib;
        loop {
            if x == ia {
                return true;
            }
            match dom.idom[x] {
                Some(p) if p != x => x = p,
                _ => return false,
            }
        }
    }

    /// `a` 严格支配 `b`（外层 op 算支配内部；图 region 里同块的都算）（MLIR `DominanceInfo::properlyDominates`）
    fn properly_dominates(&self, a: OpId, b: OpId) -> bool {
        let Some(ba) = self.ssa.op(a).parent_block() else { return false };
        // 图 region 里同块的 op 不分先后，互相支配（连自身也算）
        let graph = self.ssa.block(ba).parent_op().is_some_and(|p| self.ctx.has_trait(self.ssa.op(p).data(), Traits::HAS_ONLY_GRAPH_REGION));
        if a == b {
            return graph;
        }
        let Some(r) = self.region_of(a) else { return false };
        let Some(b2) = self.region_ancestor(b, r) else { return false };
        if b2 == a {
            return true;
        }
        let Some(bb) = self.ssa.op(b2).parent_block() else { return false };
        if ba == bb {
            return graph || self.ssa.op(a).is_before(b2);
        }
        self.block_dominates(ba, bb)
    }

    /// 上游 `happensBefore`
    fn happens_before(&self, a: OpId, b: OpId) -> bool {
        let mut x = Some(a);
        while let Some(o) = x {
            if self.proper_ancestor(o, b) {
                return false;
            }
            if self.properly_dominates(o, b) {
                return true;
            }
            x = self.ssa.op(o).parent_op();
        }
        false
    }

    /// 上游 `insideMutuallyExclusiveRegions`：在同一个 region 分支 op 的不同 region 里，且两个 region 互相到不了
    fn mutually_exclusive(&self, a: OpId, b: OpId) -> bool {
        let mut child = a;
        for p in self.ssa.op(a).ancestors() {
            if self.ancestor_or_self(p, b) {
                let ra = self.region_of(child);
                let rb = self.ssa.op(p).regions().iter().copied().find(|&r| self.region_ancestor(b, r).is_some());
                let (Some(ra), Some(rb)) = (ra, rb) else { return false };
                if ra == rb {
                    return false;
                }
                let idx = |r: RegionId| self.ssa.op(p).regions().iter().position(|&x| x == r).unwrap_or(0);
                let a2 = self.a();
                return !a2.region_reaches(p, idx(ra), idx(rb)) && !a2.region_reaches(p, idx(rb), idx(ra));
            }
            child = p;
        }
        false
    }

    /// 上游 `canUseOpDominance`
    fn can_use_dominance(&self, read: (OpId, usize), write: (OpId, usize), defs: &[ValueId]) -> bool {
        // 重复执行的 region
        for &d in defs {
            let mut r_read = self.enclosing_repetitive(self.region_of(read.0));
            let r_def = self.enclosing_repetitive(self.value_region(d));
            if r_read == r_def {
                continue;
            }
            while let Some(x) = r_read {
                let next = self.enclosing_repetitive(self.parent_region(x));
                if next == r_def || next.is_none() {
                    break;
                }
                r_read = next;
            }
            if let Some(x) = r_read
                && let Some(p) = self.ssa.region(x).parent()
                && self.ancestor_or_self(p, write.0)
            {
                return false;
            }
        }
        // 块之间的环
        if self.region_of(read.0) != self.region_of(write.0) {
            return true;
        }
        let (Some(rb), Some(wb)) = (self.ssa.op(read.0).parent_block(), self.ssa.op(write.0).parent_block()) else { return true };
        for &d in defs {
            let db = match self.ssa.value(d).def() {
                Def::Result(o, _) => self.ssa.op(o).parent_block(),
                Def::Arg(b, _) => Some(b),
                Def::Forward => None,
            };
            if self.reachable(rb, wb, db) && self.reachable(wb, rb, db) {
                return false;
            }
        }
        true
    }
}
