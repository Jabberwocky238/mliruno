//! The canonicalization patterns of a region branch op (upstream `ControlFlowInterfaces.cpp`'s
//! `populateRegionBranchOpInterfaceCanonicalizationPatterns` and
//! `populateRegionBranchOpInterfaceInliningPattern`), over the region dataflow its
//! `RegionBranchOpInterface` gives: a successor input of one reachable value takes it
//! ([`MakeRegionBranchOpSuccessorInputsDead`]), duplicate successor inputs one
//! ([`RemoveDuplicateSuccessorInputUses`]), a dead set of tied successor inputs goes with its
//! successor operands ([`RemoveDeadRegionBranchOpSuccessorInputs`]), and an op of one acyclic
//! path through it is inlined ([`InlineRegionBranchOp`]). Each is generic over the op `T` it
//! is a pattern of; what is particular to `T` is its [`RegionBranchCanonicalize`].

use alloc::vec::Vec;
use core::marker::PhantomData;
use mlircontext::{Attribute, BlockId, Contains, Def, OpId, Part, RegionId, ValueId, SSA};
use mlirformat::{Operand, Point, RegionBranchOpInterface, RegionBranchTerminatorOpInterface, RegionBranchTerminatorOpInterfaceOps, RegionBranchTerminatorOpInterfaceVisitor, Succ};

use mlirformat::arith;

use crate::rewrite::{Pattern, Rewriter};

/// What the region branch patterns ask of op `Self` beyond its `RegionBranchOpInterface`
pub trait RegionBranchCanonicalize<'a, O>: RegionBranchOpInterface<'a> + Sized {
    /// `eraseOpResults`: `op` made again without its results `dead` (in order), its regions
    /// moved into the new op, the others' uses taken by the new op's; the new op. Its operands
    /// and the arguments of its blocks are as they are now.
    fn without_results(rw: &mut Rewriter<'_, 'a, O>, op: OpId, dead: &[usize]) -> OpId;

    /// The value a non-successor input `value` (a block argument or result the region dataflow
    /// does not model) takes when `op` is inlined along its one path (upstream's
    /// `replBuilderFn`); none: `op` is not inlined (upstream's default, which must not be
    /// reached)
    fn non_successor_input(ssa: &SSA<'a, O>, op: OpId, value: ValueId) -> Option<ValueId> {
        let _ = (ssa, op, value);
        None
    }

    /// Whether `op` may be inlined (upstream's `matcherFn`)
    fn inlinable(ssa: &SSA<'a, O>, op: OpId) -> bool {
        let _ = (ssa, op);
        true
    }
}

/// The op `T` of `op`
fn branch<'s, 'a, O: Contains<T>, T>(ssa: &'s SSA<'a, O>, op: OpId) -> Option<&'s T> {
    ssa.get::<T>(op)
}

/// `getAllRegionBranchPoints`: the op, then each region branch terminator of its blocks
fn points<'a, O: mlirformat::Registry<'a> + RegionBranchTerminatorOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Vec<Point> {
    let mut out = alloc::vec![Point::Parent];
    for &r in ssa.regions(op) {
        for &b in ssa.blocks(r) {
            if let Some(t) = ssa.last_op(b).filter(|t| mlirformat::is_region_branch_terminator(ssa, *t)) {
                out.push(Point::Terminator(t));
            }
        }
    }
    out
}

/// The operands of `op` that are the values `values`: the last run of its operands that is
/// them (an op's entry successor operands are a run of its operands)
fn entry_operands<'a, O: mlircontext::Registry>(ssa: &SSA<'a, O>, op: OpId, values: &[ValueId]) -> Vec<Operand> {
    let all = ssa.operands(op);
    if values.is_empty() || values.len() > all.len() {
        return Vec::new();
    }
    (0..=all.len() - values.len()).rev().find(|&s| all[s..s + values.len()] == *values).map(|s| (s..s + values.len()).map(|i| (op, i)).collect()).unwrap_or_default()
}

/// The successor operands of `point` to `succ` (`getSuccessorOperands`), as operands
fn successor_operands<'a, O: mlirformat::Registry<'a> + RegionBranchTerminatorOpInterfaceOps<'a> + Contains<T>, T: RegionBranchOpInterface<'a>>(ssa: &SSA<'a, O>, op: OpId, point: Point, succ: Succ) -> Vec<Operand> {
    match point {
        Point::Parent => {
            let Some(x) = branch::<O, T>(ssa, op) else { return Vec::new() };
            entry_operands(ssa, op, &x.get_entry_successor_operands(ssa, op, succ))
        }
        Point::Terminator(t) => mlirformat::terminator_successor_operands(ssa, t, succ).unwrap_or_default(),
    }
}

/// `getSuccessorOperandInputMapping` of every branch point: each successor operand, with the
/// successor inputs it is forwarded to
fn operand_inputs<'a, O: mlirformat::Registry<'a> + RegionBranchTerminatorOpInterfaceOps<'a> + Contains<T>, T: RegionBranchOpInterface<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Vec<(Operand, Vec<ValueId>)> {
    let Some(x) = branch::<O, T>(ssa, op) else { return Vec::new() };
    let mut out: Vec<(Operand, Vec<ValueId>)> = Vec::new();
    for point in points(ssa, op) {
        for succ in x.get_successor_regions(ssa, op, point) {
            let operands = successor_operands::<O, T>(ssa, op, point, succ);
            let inputs = x.get_successor_inputs(ssa, op, succ);
            if operands.len() != inputs.len() {
                continue;
            }
            for (operand, input) in operands.into_iter().zip(inputs) {
                match out.iter_mut().find(|(o, _)| *o == operand) {
                    Some((_, is)) => is.push(input),
                    None => out.push((operand, alloc::vec![input])),
                }
            }
        }
    }
    out
}

/// `invertRegionBranchSuccessorMapping`: each successor input, with the operands forwarded to it
fn input_operands(mapping: &[(Operand, Vec<ValueId>)]) -> Vec<(ValueId, Vec<Operand>)> {
    let mut out: Vec<(ValueId, Vec<Operand>)> = Vec::new();
    for (operand, inputs) in mapping {
        for input in inputs {
            match out.iter_mut().find(|(v, _)| v == input) {
                Some((_, os)) => os.push(*operand),
                None => out.push((*input, alloc::vec![*operand])),
            }
        }
    }
    out
}

/// `computeReachableValuesFromSuccessorInput`: the values (not successor inputs) `value` may
/// have, traced back through the successor operands; none past `max`
fn reachable<'a, O: mlircontext::Registry>(ssa: &SSA<'a, O>, value: ValueId, inverse: &[(ValueId, Vec<Operand>)], max: Option<usize>) -> Option<Vec<ValueId>> {
    let mut result: Vec<ValueId> = Vec::new();
    let mut visited: Vec<ValueId> = Vec::new();
    let mut work = alloc::vec![value];
    while let Some(next) = work.pop() {
        let Some((_, operands)) = inverse.iter().find(|(v, _)| *v == next) else {
            if !result.contains(&next) {
                result.push(next);
            }
            if max.is_some_and(|m| result.len() > m) {
                return None;
            }
            continue;
        };
        for &(o, i) in operands {
            let v = ssa.operands(o)[i];
            if !visited.contains(&v) {
                visited.push(v);
                work.push(v);
            }
        }
    }
    Some(result)
}

/// `isDefinedBefore`: whether `a`, a reachable value of successor input `b` of `op`, can stand
/// for `b`: defined outside `op`, or an argument of the block `b` is an argument of
fn defined_before<'a, O: mlircontext::Registry>(ssa: &SSA<'a, O>, op: OpId, a: ValueId, b: ValueId) -> bool {
    let region_of = |v: ValueId| match ssa.def(v) {
        Def::Result(d, _) => ssa.parent_block(d).and_then(|blk| ssa.block_parent(blk)),
        Def::Arg(blk, _) => ssa.block_parent(blk),
        Def::Forward => None,
    };
    if region_of(a).and_then(|r| ssa.region_parent(r)) != Some(op) {
        return true;
    }
    match (ssa.def(a), ssa.def(b)) {
        (Def::Arg(x, _), Def::Arg(y, _)) => x == y,
        _ => false,
    }
}

/// `MakeRegionBranchOpSuccessorInputsDead`: a successor input of `T` whose one reachable value
/// can stand for it replaced by it
pub struct MakeRegionBranchOpSuccessorInputsDead<T>(PhantomData<T>);

impl<'a, O, T> Pattern<'a, O> for MakeRegionBranchOpSuccessorInputsDead<T>
where
    O: mlirformat::Registry<'a> + RegionBranchTerminatorOpInterfaceOps<'a> + Contains<T>,
    T: RegionBranchOpInterface<'a>,
{
    const NAME: &'static str = "MakeRegionBranchOpSuccessorInputsDead";

    fn matches(op: &O) -> bool {
        Contains::<T>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let inverse = input_operands(&operand_inputs::<O, T>(rw.ssa(), op));
        let mut changed = false;
        for (value, _) in &inverse {
            let ssa = rw.ssa();
            if !ssa.has_uses(*value) {
                continue;
            }
            let Some([only]) = reachable(ssa, *value, &inverse, Some(1)).as_deref().map(|r| <[ValueId; 1]>::try_from(r).ok()).flatten() else { continue };
            if !defined_before(ssa, op, only, *value) {
                continue;
            }
            rw.replace_all_uses(*value, only);
            changed = true;
        }
        changed
    }
}

/// What owns a value (the block of an argument, the op of a result), and its place there
fn owner<'a, O: mlircontext::Registry>(ssa: &SSA<'a, O>, v: ValueId) -> (Option<BlockId>, Option<OpId>, u32) {
    match ssa.def(v) {
        Def::Result(o, i) => (None, Some(o), i),
        Def::Arg(b, i) => (Some(b), None, i),
        Def::Forward => (None, None, 0),
    }
}

/// `RemoveDuplicateSuccessorInputUses`: of the successor inputs of `T` of one owner forwarded
/// the same value by each predecessor, the uses of all but the first taken by it
pub struct RemoveDuplicateSuccessorInputUses<T>(PhantomData<T>);

impl<'a, O, T> Pattern<'a, O> for RemoveDuplicateSuccessorInputUses<T>
where
    O: mlirformat::Registry<'a> + RegionBranchTerminatorOpInterfaceOps<'a> + Contains<T>,
    T: RegionBranchOpInterface<'a>,
{
    const NAME: &'static str = "RemoveDuplicateSuccessorInputUses";

    fn matches(op: &O) -> bool {
        Contains::<T>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let ssa = rw.ssa();
        let mut inverse = input_operands(&operand_inputs::<O, T>(ssa, op));
        inverse.sort_by_key(|(v, _)| owner(ssa, *v).2);
        // each input's signature (predecessor, forwarded value), sorted, with its owner
        let mut canonical: Vec<((Option<BlockId>, Option<OpId>), Vec<(OpId, ValueId)>, ValueId)> = Vec::new();
        let mut replace: Vec<(ValueId, ValueId)> = Vec::new();
        for (input, operands) in &inverse {
            let mut sig: Vec<(OpId, ValueId)> = operands.iter().map(|&(o, i)| (o, ssa.operands(o)[i])).collect();
            sig.sort();
            let (b, o, _) = owner(ssa, *input);
            match canonical.iter().find(|(k, s, _)| *k == (b, o) && *s == sig) {
                Some((_, _, c)) => {
                    if ssa.has_uses(*input) {
                        replace.push((*input, *c));
                    }
                }
                None => canonical.push(((b, o), sig, *input)),
            }
        }
        for (from, to) in &replace {
            rw.replace_all_uses(*from, *to);
        }
        !replace.is_empty()
    }
}

/// Takes operand `i` of `op` out of the group it is in
fn erase_operand<'a, O: mlircontext::Registry>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, i: usize) {
    let groups = rw.ssa().group_sizes(op, Part::Operands).len();
    let Some(g) = (0..groups).find(|g| rw.ssa().group_range(op, Part::Operands, *g).contains(&i)) else { return };
    let range = rw.ssa().group_range(op, Part::Operands, g);
    let mut vs = rw.ssa().operand_group(op, g).to_vec();
    vs.remove(i - range.start);
    rw.modify(op, |ssa| ssa.set_operand_group(op, g, &vs));
}

/// `RemoveDeadRegionBranchOpSuccessorInputs`: each set of tied successor inputs of `T` (those
/// an operand is forwarded to together) none of which is used taken away, with the operands
/// forwarded to them
pub struct RemoveDeadRegionBranchOpSuccessorInputs<T>(PhantomData<T>);

impl<'a, O, T> Pattern<'a, O> for RemoveDeadRegionBranchOpSuccessorInputs<T>
where
    O: mlirformat::Registry<'a> + RegionBranchTerminatorOpInterfaceOps<'a> + Contains<T>,
    T: RegionBranchCanonicalize<'a, O>,
{
    const NAME: &'static str = "RemoveDeadRegionBranchOpSuccessorInputs";

    fn matches(op: &O) -> bool {
        Contains::<T>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let ssa = rw.ssa();
        let mapping = operand_inputs::<O, T>(ssa, op);
        // `computeTiedSuccessorInputs`: union-find over the inputs
        let mut inputs: Vec<ValueId> = Vec::new();
        let mut parent: Vec<usize> = Vec::new();
        fn find(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        let index = |v: ValueId, inputs: &mut Vec<ValueId>, parent: &mut Vec<usize>| match inputs.iter().position(|x| *x == v) {
            Some(i) => i,
            None => {
                inputs.push(v);
                parent.push(parent.len());
                inputs.len() - 1
            }
        };
        for (_, is) in &mapping {
            let first = index(is[0], &mut inputs, &mut parent);
            for v in &is[1..] {
                let k = index(*v, &mut inputs, &mut parent);
                let (a, b) = (find(&mut parent, first), find(&mut parent, k));
                if a != b {
                    parent[b] = a;
                }
            }
        }
        let roots: Vec<usize> = (0..inputs.len()).map(|i| find(&mut parent, i)).collect();
        let dead: Vec<ValueId> = (0..inputs.len()).filter(|&i| (0..inputs.len()).filter(|&j| roots[j] == roots[i]).all(|j| !ssa.has_uses(inputs[j]))).map(|i| inputs[i]).collect();
        if dead.is_empty() {
            return false;
        }
        // the operands forwarded to them, by op, last first
        let mut operands: Vec<Operand> = mapping.iter().filter(|(_, is)| is.iter().any(|v| dead.contains(v))).map(|(o, _)| *o).collect();
        operands.sort_by(|a, b| b.cmp(a));
        operands.dedup();
        let mut args: Vec<(BlockId, u32)> = Vec::new();
        let mut results: Vec<usize> = Vec::new();
        for v in &dead {
            match ssa.def(*v) {
                Def::Arg(b, i) => args.push((b, i)),
                Def::Result(_, i) => results.push(i as usize),
                Def::Forward => {}
            }
        }
        args.sort_by(|a, b| b.cmp(a));
        results.sort_unstable();
        for (o, i) in operands {
            erase_operand(rw, o, i);
        }
        for (b, i) in args {
            let parent_op = rw.ssa().block_parent_op(b).unwrap_or(op);
            rw.modify(parent_op, |ssa| ssa.erase_arg(b, i as usize));
        }
        if !results.is_empty() {
            T::without_results(rw, op, &results);
        }
        true
    }
}

/// The successors a terminator gives on constant operands: its own, or else its parent's
struct TerminatorSuccessors<'s, 'a, O>(&'s SSA<'a, O>, OpId, &'s [Option<Attribute<'a>>]);

impl<'a, O: mlirformat::Registry<'a>> RegionBranchTerminatorOpInterfaceVisitor<'a> for TerminatorSuccessors<'_, 'a, O> {
    type Out = Option<Vec<Succ>>;

    fn visit<X: RegionBranchTerminatorOpInterface<'a>>(self, x: &X) -> Option<Vec<Succ>> {
        x.get_successor_regions(self.0, self.1, self.2)
    }
}

/// `getSuccessorRegionsWithAttrs`: the successors of `point` of `op`, on the constant values of
/// the operands of the op branching (those `arith.constant`s define: the constants the region
/// branch ops of upstream branch on)
fn successors_with_constants<'a, O: mlirformat::Registry<'a> + RegionBranchTerminatorOpInterfaceOps<'a> + Contains<T> + Contains<arith::Constant<'a>>, T: RegionBranchOpInterface<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, point: Point) -> Vec<Succ> {
    let at = match point {
        Point::Parent => op,
        Point::Terminator(t) => t,
    };
    let ssa = rw.ssa();
    let consts: Vec<Option<Attribute<'a>>> = ssa.operands(at).iter().map(|v| ssa.defining_op(*v).and_then(|d| ssa.get::<arith::Constant<'a>>(d)).map(|c| c.value.clone())).collect();
    let Some(x) = branch::<O, T>(ssa, op) else { return Vec::new() };
    match point {
        Point::Parent => x.get_entry_successor_regions(ssa, op, &consts),
        Point::Terminator(t) => ssa.op(t).visit_region_branch_terminator_op_interface(TerminatorSuccessors(ssa, t, &consts)).flatten().unwrap_or_else(|| x.get_successor_regions(ssa, op, point)),
    }
}

/// `computeSingleAcyclicRegionBranchPath`: the successors along the one acyclic path through
/// `op` from the op, each region of one block ending in a region branch terminator; none where
/// there is not one such path
fn single_path<'a, O: mlirformat::Registry<'a> + RegionBranchTerminatorOpInterfaceOps<'a> + Contains<T> + Contains<arith::Constant<'a>>, T: RegionBranchOpInterface<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Vec<Succ> {
    let mut visited: Vec<RegionId> = Vec::new();
    let mut path = Vec::new();
    let mut next = Point::Parent;
    loop {
        let succs = successors_with_constants::<O, T>(rw, op, next);
        let [succ] = succs[..] else { return Vec::new() };
        path.push(succ);
        let Succ::Region(n) = succ else { return path };
        let ssa = rw.ssa();
        let region = ssa.region(op, n);
        let blocks = ssa.blocks(region);
        if blocks.len() != 1 || visited.contains(&region) {
            return Vec::new();
        }
        visited.push(region);
        let Some(t) = ssa.last_op(blocks[0]).filter(|t| mlirformat::is_region_branch_terminator(ssa, *t)) else { return Vec::new() };
        next = Point::Terminator(t);
    }
}

/// `InlineRegionBranchOp`: `T`, of recursive memory effects, whose one acyclic path from the op
/// leaves it, its regions along the path inlined before it and it replaced by what reaches it
pub struct InlineRegionBranchOp<T>(PhantomData<T>);

impl<'a, O, T> Pattern<'a, O> for InlineRegionBranchOp<T>
where
    O: mlirformat::Registry<'a> + RegionBranchTerminatorOpInterfaceOps<'a> + Contains<T> + Contains<arith::Constant<'a>>,
    T: RegionBranchCanonicalize<'a, O>,
{
    const NAME: &'static str = "InlineRegionBranchOp";

    fn matches(op: &O) -> bool {
        Contains::<T>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        if !T::inlinable(rw.ssa(), op) || !rw.ssa().spec(op).traits.set.has_recursive_memory_effects {
            return false;
        }
        let path = single_path::<O, T>(rw, op);
        if path.is_empty() || path.last() != Some(&Succ::Parent) {
            return false;
        }
        // each successor's values: the non-successor inputs (before and after the inputs) by
        // `T`, the inputs by what is forwarded; all known before anything changes
        let ssa = rw.ssa();
        let Some(x) = branch::<O, T>(ssa, op) else { return false };
        let mut plans: Vec<(Succ, Vec<Option<ValueId>>, usize)> = Vec::new();
        for &succ in &path {
            let inputs = x.get_successor_inputs(ssa, op, succ);
            let all: Vec<ValueId> = match succ {
                Succ::Parent => ssa.results(op).to_vec(),
                Succ::Region(n) => ssa.args(ssa.blocks(ssa.region(op, n))[0]).to_vec(),
            };
            let first = inputs.first().and_then(|f| all.iter().position(|v| v == f)).unwrap_or(0);
            let mut fixed = Vec::with_capacity(all.len());
            for (i, v) in all.iter().enumerate() {
                if i >= first && i < first + inputs.len() {
                    fixed.push(None);
                } else {
                    let Some(r) = T::non_successor_input(ssa, op, *v) else { return false };
                    fixed.push(Some(r));
                }
            }
            plans.push((succ, fixed, first));
        }
        rw.set_before(op);
        let mut forwarded: Vec<ValueId> = {
            let ssa = rw.ssa();
            let Some(x) = branch::<O, T>(ssa, op) else { return false };
            x.get_entry_successor_operands(ssa, op, path[0])
        };
        for (k, (succ, fixed, _)) in plans.into_iter().enumerate() {
            let mut values = Vec::with_capacity(fixed.len());
            let mut it = forwarded.iter();
            for f in fixed {
                match f {
                    Some(v) => values.push(v),
                    None => match it.next() {
                        Some(v) => values.push(*v),
                        None => return false,
                    },
                }
            }
            match succ {
                Succ::Parent => {
                    rw.replace_op(op, &values);
                    return true;
                }
                Succ::Region(n) => {
                    let block = rw.ssa().blocks(rw.ssa().region(op, n))[0];
                    let Some(term) = rw.ssa().last_op(block) else { return false };
                    let next = path[k + 1];
                    rw.inline_block(block, mlircontext::At::Before(op), &values);
                    let operands = mlirformat::terminator_successor_operands(rw.ssa(), term, next).unwrap_or_default();
                    forwarded = operands.iter().map(|&(o, i)| rw.ssa().operands(o)[i]).collect();
                    rw.erase_op(term);
                }
            }
        }
        false
    }
}
