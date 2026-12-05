//! What scf's folds and canonicalization patterns share (upstream `SCF.cpp`): regions, their
//! terminators and blocks, ifs combined, whiles aligned, parallel loops simplified, the fold of
//! `scf.if`, `scf.forall` read and promoted

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{At, Attribute, BlockId, Const, Contains, Def, Mapping, OpId, RegionId, Type, ValueId, SSA};
use mlirformat::{arith, cf, scf, tensor, Ofr};

pub(super) use super::super::_slice::{ofr_fold_list, ofr_int, ofr_mixed, ofr_parts, value_of, SliceRegistry};
use crate::rewrite::{FoldResult, Operands, Rewriter};

/// What scf's folds and patterns ask of a registry: mlirformat's (properties by name) and the
/// ops they look at or make
pub(super) trait ScfRegistry<'a>:
    SliceRegistry<'a>
    + mlirformat::RegionBranchTerminatorOpInterfaceOps<'a>
    + Contains<arith::AndI<'a>>
    + Contains<arith::CmpI<'a>>
    + Contains<arith::Select<'a>>
    + Contains<arith::XOrI<'a>>
    + Contains<cf::Br<'a>>
    + Contains<scf::ConditionOp<'a>>
    + Contains<scf::ExecuteRegion<'a>>
    + Contains<scf::For<'a>>
    + Contains<scf::ForallOp<'a>>
    + Contains<scf::If<'a>>
    + Contains<scf::IndexSwitch<'a>>
    + Contains<scf::InParallelOp<'a>>
    + Contains<scf::ParallelOp<'a>>
    + Contains<scf::ReduceOp<'a>>
    + Contains<scf::While<'a>>
    + Contains<scf::YieldOp<'a>>
    + Contains<tensor::CastOp<'a>>
{
}

impl<'a, O> ScfRegistry<'a> for O where
    O: SliceRegistry<'a>
        + mlirformat::RegionBranchTerminatorOpInterfaceOps<'a>
        + Contains<arith::AndI<'a>>
        + Contains<arith::CmpI<'a>>
        + Contains<arith::Select<'a>>
        + Contains<arith::XOrI<'a>>
        + Contains<cf::Br<'a>>
        + Contains<scf::ConditionOp<'a>>
        + Contains<scf::ExecuteRegion<'a>>
        + Contains<scf::For<'a>>
        + Contains<scf::ForallOp<'a>>
        + Contains<scf::If<'a>>
        + Contains<scf::IndexSwitch<'a>>
        + Contains<scf::InParallelOp<'a>>
        + Contains<scf::ParallelOp<'a>>
        + Contains<scf::ReduceOp<'a>>
        + Contains<scf::While<'a>>
        + Contains<scf::YieldOp<'a>>
        + Contains<tensor::CastOp<'a>>
{
}

pub(super) fn def_of<O: mlircontext::Registry + Contains<T>, T>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    ssa.defining_op(v).filter(|d| ssa.is::<T>(*d))
}

/// The property `name` of op `op`
pub(super) fn prop<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    mlirformat::Registry::prop(ssa.op(op), name)
}

pub(super) fn types<'a, O: mlircontext::Registry>(ssa: &SSA<'a, O>, vs: &[ValueId]) -> Vec<Type<'a>> {
    vs.iter().map(|v| ssa.value_type(*v).clone()).collect()
}

/// The constant value of the `arith.constant` defining `v`
pub(super) fn constant_of<'a, O: ScfRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<Attribute<'a>> {
    Some(ssa.get::<arith::Constant<'a>>(ssa.defining_op(v)?)?.value.clone())
}

/// The first block of region `r` of `op`
pub(super) fn entry<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId, r: usize) -> Option<BlockId> {
    ssa.blocks(*ssa.regions(op).get(r)?).first().copied()
}

/// The terminator of the last block of region `r` of `op`
pub(super) fn region_terminator<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId, r: usize) -> Option<OpId> {
    ssa.blocks(*ssa.regions(op).get(r)?).last().and_then(|b| ssa.last_op(*b))
}

/// The region `op` is in
pub(super) fn op_region<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> Option<RegionId> {
    ssa.parent_block(op).and_then(|b| ssa.block_parent(b))
}

/// The region `v` is defined in
pub(super) fn value_region<O: mlircontext::Registry>(ssa: &SSA<'_, O>, v: ValueId) -> Option<RegionId> {
    match ssa.def(v) {
        Def::Result(d, _) => op_region(ssa, d),
        Def::Arg(b, _) => ssa.block_parent(b),
        Def::Forward => None,
    }
}

/// Whether `inner` is `region` or nested in it
pub(super) fn region_encloses<O: mlircontext::Registry>(ssa: &SSA<'_, O>, region: RegionId, mut inner: RegionId) -> bool {
    loop {
        if inner == region {
            return true;
        }
        match ssa.region_parent(inner).and_then(|o| op_region(ssa, o)) {
            Some(r) => inner = r,
            None => return false,
        }
    }
}

/// An `scf.yield` of `values` at the end of `block`
pub(super) fn yield_at_end<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, block: BlockId, values: &[ValueId]) -> OpId {
    rw.set_end(block);
    let parts = scf::YieldOpParts { results: values.to_vec(), results_ty: types(rw.ssa(), values) };
    rw.create(scf::YieldOp::default(), scf::YieldOp::state(parts, Vec::new(), None))
}

/// `op` (an `scf.yield`) replaced by one of `values`
pub(super) fn replace_yield<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, values: &[ValueId]) {
    let parts = scf::YieldOpParts { results: values.to_vec(), results_ty: types(rw.ssa(), values) };
    rw.replace_with(op, scf::YieldOp::default(), scf::YieldOp::state(parts, Vec::new(), None));
}

/// An `arith.constant` of `value` (of type `ty`) at the insertion point
pub(super) fn arith_constant<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, value: Attribute<'a>, ty: Type<'a>) -> ValueId {
    rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result: ty }, Vec::new(), None))
}

/// An `scf.if` on `condition` of results `results`, its two regions empty, at the insertion
/// point, with the location `loc`
pub(super) fn new_if<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, condition: ValueId, results: Vec<Type<'a>>, any_region: RegionId, loc: Option<mlircontext::Str<'a>>) -> OpId {
    // the regions of the parts: state makes them empty whatever ids they are given
    let parts = scf::IfParts { condition, then_region: any_region, else_region: any_region, condition_ty: Type::I1, results };
    rw.create(scf::If::default(), scf::If::state(parts, Vec::new(), loc))
}

/// An `scf.while` of `inits` and results `results`, its two regions empty, at the insertion point
fn new_while<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, inits: Vec<ValueId>, results: Vec<Type<'a>>, any_region: RegionId) -> OpId {
    let parts = scf::WhileParts { inits_ty: types(rw.ssa(), &inits), inits, before: any_region, after: any_region, results };
    rw.create(scf::While::default(), scf::While::state(parts, Vec::new(), None))
}

pub(super) fn int_of(a: Option<&Attribute<'_>>) -> Option<i64> {
    match a? {
        Attribute::Int { lit, .. } => lit.parse().ok(),
        _ => None,
    }
}

/// The predicate of `arith.cmpi` that is true where `p` is false
pub(super) fn invert(p: i64) -> i64 {
    match p {
        0 => 1,
        1 => 0,
        2 => 5,
        3 => 4,
        4 => 3,
        5 => 2,
        6 => 9,
        7 => 8,
        8 => 7,
        _ => 6,
    }
}

fn is_one<'a, O: ScfRegistry<'a>>(b: &SSA<'a, O>, v: ValueId) -> bool {
    match constant_of(b, v) {
        Some(Attribute::Bool(true)) => true,
        Some(a) => Const::try_from(&a).ok().and_then(|c| c.as_int()).is_some_and(|i| i.is_one()),
        None => false,
    }
}

/// Two `scf.if`s in a row on the same condition (or its negation) made one (upstream `CombineIfs`)
pub(super) fn combine_ifs<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, next: OpId) -> bool {
    let b = rw.ssa();
    let Some(prev) = b.prev_op(next) else { return false };
    if !b.is::<scf::If<'a>>(prev) {
        return false;
    }
    let (nc, pc) = (b.operand(next, 0), b.operand(prev, 0));
    let has_else = |o: OpId| !b.blocks(b.region(o, 1)).is_empty();
    let (mut next_then, mut next_else) = (None, None);
    if nc == pc {
        next_then = entry(b, next, 0);
        if has_else(next) {
            next_else = entry(b, next, 1);
        }
    }
    let is_not_of = |x: ValueId, of: ValueId| def_of::<O, arith::XOrI<'a>>(b, x).is_some_and(|n| b.operand(n, 0) == of && is_one(b, b.operand(n, 1)));
    if is_not_of(nc, pc) || is_not_of(pc, nc) {
        next_else = entry(b, next, 0);
        if has_else(next) {
            next_then = entry(b, next, 1);
        }
    }
    if next_then.is_none() && next_else.is_none() {
        return false;
    }
    let Some(then_yield) = region_terminator(b, prev, 0) else { return false };
    let prev_then_vals = b.operands(then_yield).to_vec();
    let prev_else_vals = if has_else(prev) { region_terminator(b, prev, 1).map(|y| b.operands(y).to_vec()).unwrap_or_default() } else { Vec::new() };
    let then_region = next_then.and_then(|blk| b.block_parent(blk));
    let else_region = next_else.and_then(|blk| b.block_parent(blk));
    for (i, r) in b.results(prev).to_vec().into_iter().enumerate() {
        let Some(&ev) = prev_else_vals.get(i) else { continue };
        for u in rw.ssa().uses(r).to_vec().into_iter().rev() {
            let Some(ur) = op_region(rw.ssa(), u.op) else { continue };
            if then_region.is_some_and(|t| region_encloses(rw.ssa(), t, ur)) {
                rw.set_operand(u.op, u.index as usize, prev_then_vals[i]);
            } else if else_region.is_some_and(|e| region_encloses(rw.ssa(), e, ur)) {
                rw.set_operand(u.op, u.index as usize, ev);
            }
        }
    }
    let b = rw.ssa();
    let mut tys = types(b, b.results(prev));
    tys.extend(types(b, b.results(next)));
    let loc = b.loc(next).cloned();
    let (pt, pe) = (b.region(prev, 0), b.region(prev, 1));
    rw.set_before(next);
    let combined = new_if(rw, pc, tys, pt, loc);
    let (ct, ce) = (rw.ssa().region(combined, 0), rw.ssa().region(combined, 1));
    rw.inline_region(pt, ct, 0);
    if let Some(nt) = next_then {
        let cblk = rw.ssa().blocks(ct)[0];
        let (Some(y1), Some(y2)) = (rw.ssa().last_op(cblk), rw.ssa().last_op(nt)) else { return false };
        rw.merge_blocks(nt, cblk, &[]);
        let mut vals = rw.ssa().operands(y1).to_vec();
        vals.extend_from_slice(rw.ssa().operands(y2));
        yield_at_end(rw, cblk, &vals);
        rw.erase_op(y1);
        rw.erase_op(y2);
    }
    rw.inline_region(pe, ce, 0);
    if let Some(ne) = next_else {
        if rw.ssa().blocks(ce).is_empty() {
            let r = rw.ssa().block_parent(ne).expect("in a region");
            rw.inline_region(r, ce, 0);
        } else {
            let cblk = rw.ssa().blocks(ce)[0];
            let (Some(y1), Some(y2)) = (rw.ssa().last_op(cblk), rw.ssa().last_op(ne)) else { return false };
            rw.merge_blocks(ne, cblk, &[]);
            let mut vals = rw.ssa().operands(y1).to_vec();
            vals.extend_from_slice(rw.ssa().operands(y2));
            yield_at_end(rw, cblk, &vals);
            rw.erase_op(y1);
            rw.erase_op(y2);
        }
    }
    let n_prev = rw.ssa().results(prev).len();
    let all = rw.ssa().results(combined).to_vec();
    rw.replace_op(prev, &all[..n_prev]);
    rw.replace_op(next, &all[n_prev..]);
    true
}

/// An `scf.if` whose then block is only another `scf.if` made one on both conditions (upstream
/// `CombineNestedIfs`)
pub(super) fn combine_nested_ifs<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let Some(then_blk) = entry(b, op, 0) else { return false };
    if b.block_len(then_blk) != 2 {
        return false;
    }
    let else_blk = entry(b, op, 1);
    if else_blk.is_some_and(|e| b.block_len(e) != 1) {
        return false;
    }
    let Some(nested) = b.first_op(then_blk) else { return false };
    if !b.is::<scf::If<'a>>(nested) {
        return false;
    }
    if entry(b, nested, 1).is_some_and(|e| b.block_len(e) != 1) {
        return false;
    }
    let Some(ty) = region_terminator(b, op, 0) else { return false };
    let mut then_yield = b.operands(ty).to_vec();
    let else_yield = if else_blk.is_some() { region_terminator(b, op, 1).map(|y| b.operands(y).to_vec()).unwrap_or_default() } else { Vec::new() };
    let then_region = b.region(op, 0);
    let mut upgrade = Vec::new();
    for i in 0..then_yield.len() {
        let v = then_yield[i];
        if let Def::Result(d, k) = b.def(v)
            && d == nested
        {
            let Some(ney) = region_terminator(b, nested, 1) else { return false };
            if else_yield.get(i) != Some(&b.operand(ney, k as usize)) {
                return false;
            }
            let Some(nty) = region_terminator(b, nested, 0) else { return false };
            then_yield[i] = b.operand(nty, k as usize);
            continue;
        }
        if value_region(b, v) == Some(then_region) {
            return false;
        }
        upgrade.push(i);
    }
    let (c1, c2) = (b.operand(op, 0), b.operand(nested, 0));
    let tys = types(b, b.results(op));
    let loc = b.loc(op).cloned();
    let Some(nested_then) = entry(b, nested, 0) else { return false };
    rw.set_before(op);
    let and = rw.create(arith::AndI::default(), arith::AndI::state(arith::AndIParts { lhs: c1, rhs: c2, result: Type::I1 }, Vec::new(), loc.clone()));
    let cond = rw.ssa().result(and, 0);
    let new = new_if(rw, cond, tys, then_region, loc);
    let nt = rw.ssa().region(new, 0);
    let new_then = rw.create_block(nt, &[]);
    let mut results = rw.ssa().results(new).to_vec();
    rw.set_before(new);
    for i in upgrade {
        let ty = rw.ssa().value_type(then_yield[i]).clone();
        let parts = arith::SelectParts { condition: c1, true_value: then_yield[i], false_value: else_yield[i], condition_ty: rw.ssa().value_type(c1).clone(), result: ty };
        results[i] = rw.put(arith::Select::default(), arith::Select::state(parts, Vec::new(), None));
    }
    rw.merge_blocks(nested_then, new_then, &[]);
    let Some(old_yield) = rw.ssa().last_op(new_then) else { return false };
    rw.set_end(new_then);
    replace_yield(rw, old_yield, &then_yield);
    if !else_yield.is_empty() {
        let ne = rw.ssa().region(new, 1);
        let blk = rw.create_block(ne, &[]);
        yield_at_end(rw, blk, &else_yield);
    }
    rw.replace_op(op, &results);
    true
}

/// An `scf.while` whose condition forwards the before block's arguments in another order made
/// with them in order (upstream `WhileOpAlignBeforeArgs`)
pub(super) fn align_before_args<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let (Some(before), Some(term)) = (entry(b, op, 0), region_terminator(b, op, 0)) else { return false };
    let before_args = b.args(before).to_vec();
    let term_args: Vec<ValueId> = b.operands(term)[1..].to_vec();
    if before_args == term_args {
        return false;
    }
    let unique: BTreeSet<_> = term_args.iter().collect();
    if unique.len() != term_args.len() || before_args.len() != term_args.len() {
        return false;
    }
    let mut mapping = vec![0usize; before_args.len()];
    for (i, a) in before_args.iter().enumerate() {
        let Some(j) = term_args.iter().position(|x| x == a) else { return false };
        mapping[j] = i;
    }
    let cond = b.operand(term, 0);
    let parts = scf::ConditionOpParts { condition: cond, args_ty: types(b, &before_args), args: before_args.clone(), condition_ty: Type::I1 };
    rw.replace_with(term, scf::ConditionOp::default(), scf::ConditionOp::state(parts, Vec::new(), None));
    let b = rw.ssa();
    let Some(after) = entry(b, op, 1) else { return false };
    let mut tys = vec![Type::Index; before_args.len()];
    for (i, j) in mapping.iter().enumerate() {
        tys[*j] = b.value_type(b.result(op, i)).clone();
    }
    let inits = b.operands(op).to_vec();
    let init_types = types(b, &inits);
    let any = b.region(op, 0);
    rw.set_before(op);
    let new = new_while(rw, inits, tys.clone(), any);
    let (r0, r1) = (rw.ssa().region(new, 0), rw.ssa().region(new, 1));
    let nb = rw.create_block(r0, &init_types);
    let na = rw.create_block(r1, &tys);
    let mut results = vec![rw.ssa().result(new, 0); before_args.len()];
    let mut after_args = results.clone();
    for (i, j) in mapping.iter().enumerate() {
        results[i] = rw.ssa().result(new, *j);
        after_args[i] = rw.ssa().args(na)[*j];
    }
    let nb_args = rw.ssa().args(nb).to_vec();
    rw.inline_block(before, At::End(nb), &nb_args);
    rw.inline_block(after, At::End(na), &after_args);
    rw.replace_op(op, &results);
    true
}

/// An `scf.if` on the condition of an `scf.while`, right before it, moved into the after region
/// (upstream `WhileMoveIfDown`)
pub(super) fn while_move_if_down<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let Some(cond_op) = region_terminator(b, op, 0) else { return false };
    let Some(if_op) = b.prev_op(cond_op) else { return false };
    if !b.is::<scf::If<'a>>(if_op) || b.operand(if_op, 0) != b.operand(cond_op, 0) {
        return false;
    }
    if entry(b, if_op, 1).is_some_and(|e| b.block_len(e) != 1) {
        return false;
    }
    let (Some(after), Some(ty), Some(ey)) = (entry(b, op, 1), region_terminator(b, if_op, 0), region_terminator(b, if_op, 1)) else { return false };
    let args: Vec<ValueId> = b.operands(cond_op)[1..].to_vec();
    for (idx, a) in args.iter().enumerate() {
        let ib = rw.ssa();
        if let Some(k) = ib.results(if_op).iter().position(|r| r == a) {
            let (then_v, else_v) = (ib.operand(ty, k), ib.operand(ey, k));
            let (res, aarg) = (ib.result(if_op, k), ib.args(after)[idx]);
            rw.replace_all_uses(res, else_v);
            rw.replace_all_uses(aarg, then_v);
        }
    }
    let b = rw.ssa();
    let then_r = b.region(if_op, 0);
    let before_r = b.region(op, 0);
    let mut extra: Vec<ValueId> = Vec::new();
    for o in b.preorder(if_op).skip(1) {
        if !op_region(b, o).is_some_and(|r| region_encloses(b, then_r, r)) {
            continue;
        }
        for v in b.operands(o) {
            if value_region(b, *v) == Some(before_r) && !extra.contains(v) {
                extra.push(*v);
            }
        }
    }
    let extra_types = types(b, &extra);
    let mut tys = types(b, b.results(op));
    tys.extend(extra_types.clone());
    let inits = b.operands(op).to_vec();
    let (r0, r1) = (b.region(op, 0), b.region(op, 1));
    rw.set_before(op);
    let new = new_while(rw, inits, tys, r0);
    let (n0, n1) = (rw.ssa().region(new, 0), rw.ssa().region(new, 1));
    rw.inline_region(r0, n0, 0);
    rw.inline_region(r1, n1, 0);
    let new_after = rw.ssa().blocks(n1)[0];
    let added: Vec<ValueId> = extra_types.into_iter().map(|t| rw.modify(new, |s| s.add_arg(new_after, t, None))).collect();
    let mut cops = rw.ssa().operands(cond_op)[1..].to_vec();
    cops.extend(extra.iter().copied());
    let c = rw.ssa().operand(cond_op, 0);
    let parts = scf::ConditionOpParts { condition: c, args_ty: types(rw.ssa(), &cops), args: cops, condition_ty: Type::I1 };
    rw.replace_with(cond_op, scf::ConditionOp::default(), scf::ConditionOp::state(parts, Vec::new(), None));
    for (v, a) in extra.iter().zip(&added) {
        let in_then: Vec<_> = rw.ssa().uses(*v).iter().filter(|u| op_region(rw.ssa(), u.op).is_some_and(|r| region_encloses(rw.ssa(), then_r, r))).copied().collect();
        for u in in_then {
            rw.set_operand(u.op, u.index as usize, *a);
        }
    }
    let (Some(then_y), Some(then_blk)) = (region_terminator(rw.ssa(), if_op, 0), entry(rw.ssa(), if_op, 0)) else { return false };
    rw.erase_op(then_y);
    rw.inline_block(then_blk, At::Start(new_after), &[]);
    rw.erase_op(if_op);
    let n = rw.ssa().results(op).len();
    let res = rw.ssa().results(new)[..n].to_vec();
    rw.replace_op(op, &res);
    true
}

fn const_trip_count<'a, O: ScfRegistry<'a>>(b: &SSA<'a, O>, lb: ValueId, ub: ValueId, step: ValueId) -> Option<i64> {
    trip_count(b, Ofr::V(lb), Ofr::V(ub), Ofr::V(step))
}

/// The trip count of a loop from `lb` to `ub` by `step`, when known
pub(super) fn trip_count<'a, O: ScfRegistry<'a>>(b: &SSA<'a, O>, lb: Ofr, ub: Ofr, step: Ofr) -> Option<i64> {
    if lb == ub {
        return Some(0);
    }
    let (l, u, s) = (ofr_int(b, lb)?, ofr_int(b, ub)?, ofr_int(b, step)?);
    if s <= 0 {
        return None;
    }
    Some(if u <= l { 0 } else { (u - l + s - 1) / s })
}

/// The dims of an `scf.parallel` of one iteration dropped, the loop gone when it has none or no
/// dim left (upstream `ParallelOpSingleOrZeroIterationDimsFolder`)
pub(super) fn parallel_single_or_zero<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let (lbs, ubs, steps, inits) = (scf::ParallelOp::lower_bound(b, op).to_vec(), scf::ParallelOp::upper_bound(b, op).to_vec(), scf::ParallelOp::step(b, op).to_vec(), scf::ParallelOp::init_vals(b, op).to_vec());
    let n = lbs.len();
    let Some(body_blk) = entry(b, op, 0) else { return false };
    let ivs = b.args(body_blk).to_vec();
    let mut map = Mapping::new();
    let (mut nl, mut nu, mut ns) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..n {
        match const_trip_count(b, lbs[i], ubs[i], steps[i]) {
            Some(0) => {
                rw.replace_op(op, &inits);
                return true;
            }
            Some(1) => {
                map.map_value(ivs[i], lbs[i]);
                continue;
            }
            _ => {}
        }
        nl.push(lbs[i]);
        nu.push(ubs[i]);
        ns.push(steps[i]);
    }
    if nl.len() == n {
        return false;
    }
    rw.set_before(op);
    if nl.is_empty() {
        let body: Vec<OpId> = rw.ssa().block_ops(body_blk).collect();
        let Some((reduce, others)) = body.split_last() else { return false };
        for o in others {
            rw.clone_op(*o, &mut map);
        }
        let reduce_ops = rw.ssa().operands(*reduce).to_vec();
        let mut results = Vec::new();
        for (i, r) in rw.ssa().regions(*reduce).to_vec().into_iter().enumerate() {
            let blk = rw.ssa().blocks(r)[0];
            let (a0, a1) = (rw.ssa().args(blk)[0], rw.ssa().args(blk)[1]);
            map.map_value(a0, inits[results.len()]);
            map.map_value(a1, map.value(reduce_ops[i]));
            let rops: Vec<OpId> = rw.ssa().block_ops(blk).collect();
            let Some((ret, body_ops)) = rops.split_last() else { return false };
            for o in body_ops {
                rw.clone_op(*o, &mut map);
            }
            results.push(map.value(rw.ssa().operand(*ret, 0)));
        }
        rw.replace_op(op, &results);
        return true;
    }
    // the loop over the dims left, its body a copy of the old one: the induction variables of
    // the dropped dims their lower bounds
    let b = rw.ssa();
    let (region, init_vals_ty, results) = (b.region(op, 0), types(b, &inits), types(b, b.results(op)));
    let kept = nl.len();
    let parts = scf::ParallelOpParts { lower_bound: nl, upper_bound: nu, step: ns, init_vals: inits, region, lower_bound_ty: Type::Index, upper_bound_ty: Type::Index, step_ty: Type::Index, init_vals_ty, results };
    let new = rw.create(scf::ParallelOp::default(), scf::ParallelOp::state(parts, Vec::new(), None));
    let r = rw.ssa().region(new, 0);
    let nb = rw.create_block(r, &vec![Type::Index; kept]);
    let mut nargs = rw.ssa().args(nb).to_vec().into_iter();
    for (i, iv) in ivs.iter().enumerate() {
        if !matches!(const_trip_count(rw.ssa(), lbs[i], ubs[i], steps[i]), Some(1)) {
            map.map_value(*iv, nargs.next().expect("an argument per dim kept"));
        }
    }
    rw.set_end(nb);
    for o in rw.ssa().block_ops(body_blk).collect::<Vec<_>>() {
        rw.clone_op(o, &mut map);
    }
    let res = rw.ssa().results(new).to_vec();
    rw.replace_op(op, &res);
    true
}

/// An `scf.parallel` whose body is only another `scf.parallel` (no reductions) made one (upstream
/// `MergeNestedParallelLoops`)
pub(super) fn merge_nested_parallel<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let Some(outer) = entry(b, op, 0) else { return false };
    if b.block_len(outer) != 2 {
        return false;
    }
    let Some(inner) = b.first_op(outer) else { return false };
    if !b.is::<scf::ParallelOp<'a>>(inner) {
        return false;
    }
    if !scf::ParallelOp::init_vals(b, op).is_empty() || !scf::ParallelOp::init_vals(b, inner).is_empty() {
        return false;
    }
    if b.args(outer).iter().any(|a| b.operands(inner).contains(a)) {
        return false;
    }
    let cat = |x: &[ValueId], y: &[ValueId]| -> Vec<ValueId> { x.iter().chain(y).copied().collect() };
    let lbs = cat(scf::ParallelOp::lower_bound(b, op), scf::ParallelOp::lower_bound(b, inner));
    let ubs = cat(scf::ParallelOp::upper_bound(b, op), scf::ParallelOp::upper_bound(b, inner));
    let steps = cat(scf::ParallelOp::step(b, op), scf::ParallelOp::step(b, inner));
    let Some(inner_blk) = entry(b, inner, 0) else { return false };
    let (oargs, iargs) = (b.args(outer).to_vec(), b.args(inner_blk).to_vec());
    let inner_ops: Vec<OpId> = b.block_ops(inner_blk).collect();
    let inner_ops = inner_ops[..inner_ops.len() - 1].to_vec();
    let k = lbs.len();
    let region = b.region(op, 0);
    rw.set_before(op);
    let parts = scf::ParallelOpParts { lower_bound: lbs, upper_bound: ubs, step: steps, init_vals: Vec::new(), region, lower_bound_ty: Type::Index, upper_bound_ty: Type::Index, step_ty: Type::Index, init_vals_ty: Vec::new(), results: Vec::new() };
    let new = rw.create(scf::ParallelOp::default(), scf::ParallelOp::state(parts, Vec::new(), None));
    let r = rw.ssa().region(new, 0);
    let nb = rw.create_block(r, &vec![Type::Index; k]);
    let nargs = rw.ssa().args(nb).to_vec();
    let mut map = Mapping::new();
    for (a, v) in oargs.iter().chain(&iargs).zip(&nargs) {
        map.map_value(*a, *v);
    }
    rw.set_end(nb);
    for o in inner_ops {
        rw.clone_op(o, &mut map);
    }
    let parts = scf::ReduceOpParts { operands: Vec::new(), reductions: Vec::new(), operands_ty: Vec::new() };
    rw.create(scf::ReduceOp::default(), scf::ReduceOp::state(parts, Vec::new(), None));
    rw.replace_op(op, &[]);
    true
}

/// `scf.if` folds on the negation of a condition: on the condition, its regions swapped
pub(super) fn fold_if<'a, O: ScfRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
    let (then_r, else_r) = (b.region(op, 0), b.region(op, 1));
    if b.blocks(else_r).is_empty() {
        return FoldResult::Failed;
    }
    let Some(xor) = def_of::<O, arith::XOrI<'a>>(b, b.operand(op, 0)) else { return FoldResult::Failed };
    if !is_one(b, b.operand(xor, 1)) {
        return FoldResult::Failed;
    }
    let lhs = b.operand(xor, 0);
    b.set_operand(op, 0, lhs);
    let (tb, eb) = (b.blocks(then_r).to_vec(), b.blocks(else_r).to_vec());
    for (i, blk) in eb.iter().enumerate() {
        b.move_block(*blk, then_r, i);
    }
    for (i, blk) in tb.iter().enumerate() {
        b.move_block(*blk, else_r, i);
    }
    FoldResult::InPlace
}

// ---- scf.forall ----

/// An `scf.forall`'s mixed bounds, shared outputs and body block
pub(super) struct Forall {
    pub(super) bounds: [Vec<Ofr>; 3],
    pub(super) outputs: Vec<ValueId>,
    pub(super) block: BlockId,
}

impl Forall {
    pub(super) fn of<'a, O: ScfRegistry<'a>>(b: &SSA<'a, O>, op: OpId) -> Option<Self> {
        let f = b.get::<scf::ForallOp<'a>>(op)?;
        let st = |a: &Attribute<'_>| a.dense_values().unwrap_or_default();
        let bounds = [
            ofr_mixed(&st(&f.static_lower_bound), scf::ForallOp::dynamic_lower_bound(b, op)),
            ofr_mixed(&st(&f.static_upper_bound), scf::ForallOp::dynamic_upper_bound(b, op)),
            ofr_mixed(&st(&f.static_step), scf::ForallOp::dynamic_step(b, op)),
        ];
        Some(Forall { bounds, outputs: scf::ForallOp::outputs(b, op).to_vec(), block: entry(b, op, 0)? })
    }

    pub(super) fn rank(&self) -> usize {
        self.bounds[0].len()
    }

    /// The induction variables and the shared outputs' arguments of the body
    pub(super) fn args<'b, O: mlircontext::Registry>(&self, b: &'b SSA<'_, O>) -> (&'b [ValueId], &'b [ValueId]) {
        b.args(self.block).split_at(self.rank())
    }

    /// The `tensor.parallel_insert_slice`s into `arg` (a shared output's argument)
    pub(super) fn combining<'a, O: ScfRegistry<'a>>(b: &SSA<'a, O>, arg: ValueId) -> Vec<OpId> {
        b.uses(arg).iter().map(|u| u.op).filter(|o| b.is::<tensor::ParallelInsertSliceOp<'a>>(*o)).collect()
    }
}

/// A new `scf.forall` like `op` (its mapping, discardable attributes, location), over `bounds` sharing `outputs`, its region empty,
/// at the insertion point
pub(super) fn new_forall<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, bounds: &[Vec<Ofr>; 3], outputs: &[ValueId]) -> OpId {
    let attrs = rw.ssa().attrs(op).to_vec();
    let loc = rw.ssa().loc(op).cloned();
    let b = rw.ssa();
    let mapping = b.get::<scf::ForallOp<'a>>(op).and_then(|f| f.mapping.clone());
    let [(lb, static_lower_bound), (ub, static_upper_bound), (st, static_step)] = bounds.clone().map(|x| ofr_parts(&x));
    let tys = types(b, outputs);
    let region = b.region(op, 0);
    let parts = scf::ForallOpParts { dynamic_lower_bound: lb, dynamic_upper_bound: ub, dynamic_step: st, outputs: outputs.to_vec(), region, dynamic_lower_bound_ty: Type::Index, dynamic_upper_bound_ty: Type::Index, dynamic_step_ty: Type::Index, outputs_ty: tys.clone(), results: tys };
    rw.create(scf::ForallOp { static_lower_bound, static_upper_bound, static_step, mapping }, scf::ForallOp::state(parts, attrs, loc))
}

/// `scf.forall` `op` of one iteration replaced by its body, its parallel inserts by inserts
pub(super) fn promote<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) {
    let Some(f) = Forall::of(rw.ssa(), op) else { return };
    rw.set_before(op);
    let mut args: Vec<ValueId> = f.bounds[0].iter().map(|lb| value_of(rw, *lb)).collect();
    args.extend_from_slice(&f.outputs);
    let term = rw.ssa().last_op(f.block).expect("a terminator");
    rw.inline_block(f.block, At::Before(op), &args);
    rw.set_after(op);
    let loc = rw.ssa().loc(op).cloned();
    let inner = rw.ssa().blocks(rw.ssa().region(term, 0))[0];
    let mut results = Vec::new();
    for y in rw.ssa().block_ops(inner).collect::<Vec<_>>() {
        let Some(p) = rw.ssa().get::<tensor::ParallelInsertSliceOp<'a>>(y).cloned() else { continue };
        let s = rw.ssa();
        let (source, dest) = (s.operand(y, 0), s.operand(y, 1));
        let lists = (tensor::ParallelInsertSliceOp::offsets(s, y).to_vec(), tensor::ParallelInsertSliceOp::sizes(s, y).to_vec(), tensor::ParallelInsertSliceOp::strides(s, y).to_vec());
        let parts = tensor::InsertSliceOpParts { source, dest, offsets: lists.0, sizes: lists.1, strides: lists.2, source_ty: s.value_type(source).clone(), offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: s.value_type(dest).clone() };
        let op2 = tensor::InsertSliceOp { static_offsets: p.static_offsets, static_sizes: p.static_sizes, static_strides: p.static_strides };
        let n = rw.create(op2, tensor::InsertSliceOp::state(parts, Vec::new(), loc.clone()));
        results.push(rw.ssa().result(n, 0));
    }
    let old = rw.ssa().results(op).to_vec();
    for (r, n) in old.iter().zip(&results) {
        rw.replace_all_uses(*r, *n);
    }
    rw.erase_op(term);
    rw.erase_op(op);
}

/// Whether casting `source` to `target` keeps every static dim (upstream
/// `tensor::preservesStaticInformation`)
pub(super) fn preserves_static(source: &Type<'_>, target: &Type<'_>) -> bool {
    use mlircontext::{Dim, ShapedKind};
    let (Type::Shaped(s), Type::Shaped(t)) = (source, target) else { return false };
    let (Some(ss), Some(ts)) = (&s.shape, &t.shape) else { return false };
    s.kind == ShapedKind::Tensor && t.kind == s.kind && s.elem == t.elem && s.extras == t.extras && ss.len() == ts.len() && !ss.iter().zip(ts).any(|(a, b)| matches!(a, Dim::Static(_)) && !matches!(b, Dim::Static(_)))
}
