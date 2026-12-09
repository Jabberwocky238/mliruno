//! 挂在"region 分支"行为上的通用规则（MLIR `ControlFlowInterfaces.cpp` 的
//! `populateRegionBranchOpInterfaceCanonicalizationPatterns` 与 `...InliningPattern`）。
//!
//! 每条规则按根 op 类型 `T` 泛型，由用到它的方言为自己的 op 逐个登记（MLIR 里也是按 op 名登记的）；
//! 数据流从 [`RegionBranchTable`](crate::RegionBranchTable) 查。

use alloc::rc::Rc;
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{BlockId, OpId, RegionId, Traits, ValueId};
use mlirformat::{Def, SsaCfg};
use smallvec::SmallVec;

use super::super::region_branch::{InputOperands, Operand, OperandInputs, Point, RegionBranch, Successor, invert};
use super::{Rewriter, Rule};
use crate::BranchCx;

/// 后继操作数 ↔ 后继输入（两个方向都算好）
pub(super) type BranchMap = Rc<Branches>;

pub(super) struct Branches {
    /// 后继操作数 → 后继输入
    map: OperandInputs,
    /// 后继输入 → 流向它的后继操作数（[`invert`]）
    inv: InputOperands,
}

/// 后继操作数 → 后继输入（按 MLIR 的 `getSuccessorRegions`，不看操作数的常量）；只在规则开头、改 IR 之前调用，
/// 同一次 `RuleTable::apply` 里重复的查询直接取上次的结果
fn mapping<T: for<'b> RegionBranch<'b>>(rw: &mut Rewriter<'_, '_>, root: &T, op: OpId) -> Option<BranchMap> {
    if let Some((o, m)) = &rw.branch_map
        && *o == op
    {
        return m.clone();
    }
    let m = {
        let (ssa, fold, ctx, table) = (rw.ssa(), rw.behaviors().fold(), rw.ctx(), rw.behaviors().region());
        let konst = |v: ValueId| fold.constant_ref(ctx, ssa, ssa.value(v).defining_op()?);
        let cx = BranchCx::new(ssa, &konst, false);
        if table.covers(ssa, op) {
            root.operand_inputs(table, &cx, op).map(|map| Rc::new(Branches { inv: invert(&map), map }))
        } else {
            None
        }
    };
    rw.branch_map = Some((op, m.clone()));
    m
}

/// 值所在的块
fn block_of(ssa: &SsaCfg<'_>, v: ValueId) -> Option<BlockId> {
    match ssa.value(v).def() {
        Def::Arg(b, _) => Some(b),
        Def::Result(o, _) => ssa.op(o).parent_block(),
        Def::Forward => None,
    }
}

/// 可达值 `a` 能否代替后继输入 `b`（MLIR 的 `isDefinedBefore`）
fn defined_before(ssa: &SsaCfg<'_>, op: OpId, a: ValueId, b: ValueId) -> bool {
    let inside = block_of(ssa, a).and_then(|blk| ssa.block(blk).parent()).and_then(|r| ssa.region(r).parent()) == Some(op);
    if !inside {
        return true;
    }
    match (ssa.value(a).def(), ssa.value(b).def()) {
        (_, Def::Result(..)) => false,
        (Def::Arg(x, _), Def::Arg(y, _)) => x == y,
        _ => false,
    }
}

/// 后继输入只可能取一个不是后继输入的值时，它的使用改用那个值（`MakeRegionBranchOpSuccessorInputsDead`）
pub(super) struct MakeSuccessorInputsDead<T>(PhantomData<fn() -> T>);

impl<T> MakeSuccessorInputsDead<T> {
    pub(super) fn new() -> Self {
        Self(PhantomData)
    }
}

impl<'a, T: for<'b> RegionBranch<'b>> Rule<'a> for MakeSuccessorInputsDead<T> {
    type Root = T;

    fn rewrite(&self, root: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(map) = mapping(rw, root, op) else { return false };
        let inv = &map.inv;
        let mut changed = false;
        // 各个值共用的缓冲区（个数很少，线性查找即可；放在栈上）
        let (mut found, mut visited, mut work): (SmallVec<[ValueId; 4]>, SmallVec<[ValueId; 4]>, SmallVec<[ValueId; 4]>) = Default::default();
        for (value, _) in inv {
            if !rw.ssa().value(*value).has_uses() {
                continue;
            }
            // 往回追后继操作数，直到不是后继输入的值；超过一个就放弃
            found.clear();
            visited.clear();
            work.clear();
            work.push(*value);
            let mut many = false;
            while let Some(next) = work.pop() {
                match inv.iter().find(|e| e.0 == next) {
                    None => {
                        if !found.contains(&next) {
                            found.push(next);
                        }
                        if found.len() > 1 {
                            many = true;
                            break;
                        }
                    }
                    Some(e) => {
                        for &(o, i) in &e.1 {
                            let v = rw.ssa().op(o).operand(i);
                            if !visited.contains(&v) {
                                visited.push(v);
                                work.push(v);
                            }
                        }
                    }
                }
            }
            let Some(&a) = found.first() else { continue };
            if many || !defined_before(rw.ssa(), op, a, *value) {
                continue;
            }
            rw.replace_all_uses(*value, a);
            changed = true;
        }
        changed
    }
}

/// 值或块参数的序号
fn number(ssa: &SsaCfg<'_>, v: ValueId) -> u32 {
    match ssa.value(v).def() {
        Def::Arg(_, i) | Def::Result(_, i) => i,
        Def::Forward => 0,
    }
}

/// 所属：块参数的块，或结果的 op
#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    Block(BlockId),
    Op(OpId),
}

fn owner(ssa: &SsaCfg<'_>, v: ValueId) -> Option<Owner> {
    match ssa.value(v).def() {
        Def::Arg(b, _) => Some(Owner::Block(b)),
        Def::Result(o, _) => Some(Owner::Op(o)),
        Def::Forward => None,
    }
}

/// 一个后继输入的来历：每个前驱操作数（所在 op）传来的值，排好序
type Signature = Vec<(OpId, ValueId)>;

/// 同一处、每个前驱都传同样值的后继输入，只留第一个，其余的使用改用它（`RemoveDuplicateSuccessorInputUses`）
pub(super) struct RemoveDuplicateSuccessorInputUses<T>(PhantomData<fn() -> T>);

impl<T> RemoveDuplicateSuccessorInputUses<T> {
    pub(super) fn new() -> Self {
        Self(PhantomData)
    }
}

impl<'a, T: for<'b> RegionBranch<'b>> Rule<'a> for RemoveDuplicateSuccessorInputUses<T> {
    type Root = T;

    fn rewrite(&self, root: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(map) = mapping(rw, root, op) else { return false };
        // 只有同属一处（同一个块的参数，或同一个 op 的结果）的后继输入之间才会互相替换；没有这样的两个（多数情况）就不必往下算
        let ssa = rw.ssa();
        let shared = map.inv.iter().enumerate().any(|(i, a)| {
            let own = owner(ssa, a.0);
            own.is_some() && map.inv[..i].iter().any(|b| owner(ssa, b.0) == own)
        });
        if !shared {
            return false;
        }
        let mut inputs: Vec<&(ValueId, SmallVec<[Operand; 2]>)> = map.inv.iter().collect();
        inputs.sort_by_key(|e| number(rw.ssa(), e.0));
        // (各前驱传来的值, 所属, 留下的那个输入)
        let mut canonical: Vec<(Signature, Owner, ValueId)> = Vec::new();
        let mut changed = false;
        for (input, operands) in inputs {
            let mut sig: Vec<(OpId, ValueId)> = operands.iter().map(|&(o, i)| (o, rw.ssa().op(o).operand(i))).collect();
            sig.sort();
            let Some(own) = owner(rw.ssa(), *input) else { continue };
            match canonical.iter().find(|c| c.0 == sig && c.1 == own) {
                Some(c) => {
                    if rw.ssa().value(*input).has_uses() {
                        let c = c.2;
                        rw.replace_all_uses(*input, c);
                        changed = true;
                    }
                }
                None => canonical.push((sig, own, *input)),
            }
        }
        changed
    }
}

/// 删掉没人用的后继输入（连同绑在一起的、以及流向它们的后继操作数）（`RemoveDeadRegionBranchOpSuccessorInputs`）
pub(super) struct RemoveDeadSuccessorInputs<T>(PhantomData<fn() -> T>);

impl<T> RemoveDeadSuccessorInputs<T> {
    pub(super) fn new() -> Self {
        Self(PhantomData)
    }
}

impl<'a, T: for<'b> RegionBranch<'b>> Rule<'a> for RemoveDeadSuccessorInputs<T> {
    type Root = T;

    fn rewrite(&self, root: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(map) = mapping(rw, root, op) else { return false };
        // 只删整组都没人用的后继输入：都有人用时（多数情况）不必建并查集
        if map.inv.iter().all(|(v, _)| rw.ssa().value(*v).has_uses()) {
            return false;
        }
        // 绑在一起的后继输入：同一个后继操作数流向的都在一组（并查集）
        let mut members: Vec<ValueId> = Vec::new();
        let mut parent: Vec<usize> = Vec::new();
        fn find(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        let index = |v: ValueId, members: &mut Vec<ValueId>, parent: &mut Vec<usize>| match members.iter().position(|&m| m == v) {
            Some(i) => i,
            None => {
                members.push(v);
                parent.push(parent.len());
                parent.len() - 1
            }
        };
        for (_, inputs) in &map.map {
            let first = index(inputs[0], &mut members, &mut parent);
            for &v in &inputs[1..] {
                let k = index(v, &mut members, &mut parent);
                let (a, b) = (find(&mut parent, first), find(&mut parent, k));
                if a != b {
                    parent[b] = a;
                }
            }
        }
        let roots: Vec<usize> = (0..members.len()).map(|i| find(&mut parent, i)).collect();
        let mut remove: Vec<ValueId> = Vec::new();
        let mut seen_roots: Vec<usize> = Vec::new();
        for &r in &roots {
            if seen_roots.contains(&r) {
                continue;
            }
            seen_roots.push(r);
            let set: Vec<ValueId> = (0..members.len()).filter(|&i| roots[i] == r).map(|i| members[i]).collect();
            if set.iter().all(|&v| !rw.ssa().value(v).has_uses()) {
                remove.extend(set);
            }
        }
        if remove.is_empty() {
            return false;
        }
        // 要一起删的后继操作数，按所属 op 分组
        let inv = &map.inv;
        let mut operands: Vec<(OpId, Vec<usize>)> = Vec::new();
        for v in &remove {
            for &(o, i) in inv.iter().find(|e| e.0 == *v).map(|e| e.1.as_slice()).unwrap_or(&[]) {
                match operands.iter_mut().find(|e| e.0 == o) {
                    Some(e) => {
                        if !e.1.contains(&i) {
                            e.1.push(i);
                        }
                    }
                    None => operands.push((o, alloc::vec![i])),
                }
            }
        }
        let mut args: Vec<(BlockId, Vec<usize>)> = Vec::new();
        let mut results: Vec<usize> = Vec::new();
        for &v in &remove {
            match rw.ssa().value(v).def() {
                Def::Arg(b, i) => match args.iter_mut().find(|e| e.0 == b) {
                    Some(e) => e.1.push(i as usize),
                    None => args.push((b, alloc::vec![i as usize])),
                },
                Def::Result(_, i) => results.push(i as usize),
                Def::Forward => {}
            }
        }
        for (o, idxs) in operands {
            rw.erase_operands(o, &idxs);
        }
        for (b, idxs) in args {
            rw.erase_block_args(b, &idxs);
        }
        if !results.is_empty() {
            rw.erase_results(op, &results);
        }
        true
    }
}

/// 只有一条从 op 进、回到 op 的无环路径时，把路径上的 region 依次内联到 op 前面（`InlineRegionBranchOp`）
pub(super) struct InlineRegionBranch<T>(PhantomData<fn() -> T>);

impl<T> InlineRegionBranch<T> {
    pub(super) fn new() -> Self {
        Self(PhantomData)
    }
}

/// 从 op 出发、回到 op 的唯一无环路径（按操作数的常量缩小去向）；没有或不止一条时为 `None`
fn single_path<T: for<'b> RegionBranch<'b>>(rw: &Rewriter<'_, '_>, root: &T, op: OpId) -> Option<SmallVec<[Successor; 4]>> {
    let table = rw.behaviors().region();
    let ssa = rw.ssa();
    let (fold, ctx) = (rw.behaviors().fold(), rw.ctx());
    let konst = |v: ValueId| fold.constant_ref(ctx, ssa, ssa.value(v).defining_op()?);
    let cx = BranchCx::new(ssa, &konst, true);
    let mut visited: SmallVec<[RegionId; 4]> = SmallVec::new();
    let mut path = SmallVec::new();
    let mut next = Point::Parent;
    loop {
        let succ = root.successors(&cx, op, next);
        let [s] = succ.as_slice() else { return None };
        path.push(*s);
        let Successor::Region(i) = *s else { return Some(path) };
        let r = *ssa.op(op).regions().get(i)?;
        let [b] = ssa.region(r).blocks() else { return None };
        if visited.contains(&r) {
            return None;
        }
        visited.push(r);
        let t = ssa.block(*b).last_op()?;
        if !table.is_terminator(ssa, t) {
            return None;
        }
        next = Point::Terminator(t);
    }
}

impl<'a, T: for<'b> RegionBranch<'b>> Rule<'a> for InlineRegionBranch<T> {
    type Root = T;

    fn rewrite(&self, root: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let table = rw.behaviors().region();
        if !table.covers(rw.ssa(), op) || !root.inlinable() || !rw.ctx().has_trait(rw.ssa().op(op).data(), Traits::HAS_RECURSIVE_MEMORY_EFFECTS) {
            return false;
        }
        let Some(path) = single_path(rw, root, op) else { return false };
        // 先算好每一站不是后继输入的值换成什么，换不了就不做
        let mut plans: Vec<(core::ops::Range<usize>, Vec<Option<ValueId>>)> = Vec::new();
        for &s in &path {
            let ssa = rw.ssa();
            let values: Vec<ValueId> = match s {
                Successor::Region(i) => ssa.block(ssa.region(ssa.op(op).regions()[i]).blocks()[0]).args().to_vec(),
                Successor::Parent => ssa.op(op).results().to_vec(),
            };
            let range = root.inputs(ssa, op, s);
            let mut repl = Vec::with_capacity(values.len());
            for (k, &v) in values.iter().enumerate() {
                if range.contains(&k) {
                    repl.push(None);
                } else {
                    let Some(r) = root.non_input_replacement(ssa, op, v) else { return false };
                    repl.push(Some(r));
                }
            }
            plans.push((range, repl));
        }
        let range = root.entry_operands(path[0]);
        let mut operands: Vec<ValueId> = rw.ssa().op(op).operands()[range].to_vec();
        for (n, (&s, (range, repl))) in path.iter().zip(plans).enumerate() {
            let replacements: Vec<ValueId> = repl.iter().enumerate().map(|(k, r)| r.unwrap_or_else(|| operands[k - range.start])).collect();
            match s {
                Successor::Parent => {
                    rw.replace(op, &replacements);
                    return true;
                }
                Successor::Region(i) => {
                    let block = rw.ssa().region(rw.ssa().op(op).regions()[i]).blocks()[0];
                    let Some(t) = rw.ssa().block(block).last_op() else { return true };
                    rw.inline_block_before(block, op, &replacements);
                    if let Some((owner, range)) = table.successor_operands(rw.ssa(), op, Point::Terminator(t), path[n + 1]) {
                        operands = rw.ssa().op(owner).operands()[range].to_vec();
                    }
                    rw.erase(t);
                }
            }
        }
        true
    }
}
