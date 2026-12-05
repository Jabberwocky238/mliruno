use mlirformat::interfaces::types::Ofr;
use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::scf_hand;
use mlirformat::cf;

use mlirformat::{arith, Attribute, Type};

use crate::{Body, BlockId, Fold, Mapping, OpId, RegionId, Rewriter, ValueId};
use mlirformat::interfaces::types::{Point, Succ};
use mlirformat::{ApInt, Const};
use mlirformat::scf;
use mlirformat::tensor;

impl<'a> Body<'a> {
    pub fn region_terminator(&self, op: OpId, r: usize) -> Option<OpId> {
        let region = *self[op].regions().get(r)?;
        self[region].blocks.last().and_then(|b| self.last_op(*b))
    }

    fn entry(&self, op: OpId, r: usize) -> Option<BlockId> {
        self[self[op].regions()[r]].blocks.first().copied()
    }

    fn region_encloses(&self, region: RegionId, mut inner: RegionId) -> bool {
        loop {
            if inner == region {
                return true;
            }
            match self[self[inner].parent].parent.and_then(|b| self[b].parent) {
                Some(r) => inner = r,
                None => return false,
            }
        }
    }
}

impl<'a> Rewriter<'_, 'a> {
    fn yield_at_end(&mut self, block: BlockId, values: &[ValueId]) -> OpId {
        self.set_end(block);
        { let o_: &[ValueId] = values; self.emit(scf::YieldOp { results: o_[0..].to_vec(), results_ty: self.body.types(&o_[0..]), ..Default::default() }) }
    }

    fn take_body(&mut self, into: RegionId, from: RegionId) {
        self.inline_region_before(from, into, None);
    }
}

pub struct ScfCanon;


fn int_of(a: Option<&Attribute<'_>>) -> Option<i64> {
    match a? {
        Attribute::Int { lit, .. } => lit.parse().ok(),
        _ => None,
    }
}

fn invert(p: i64) -> i64 {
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

fn combine_ifs(rw: &mut Rewriter<'_, '_>, next: OpId) -> bool {
    let b = &*rw.body;
    let Some(prev) = b.prev_op(next) else { return false };
    if !b[prev].is::<scf_hand::If>() {
        return false;
    }
    let (nc, pc) = (b[next].operands()[0], b[prev].operands()[0]);
    let has_else = |o: OpId| !b[b[o].regions()[1]].blocks.is_empty();
    let (mut next_then, mut next_else) = (None, None);
    if nc == pc {
        next_then = b.entry(next, 0);
        if has_else(next) {
            next_else = b.entry(next, 1);
        }
    }
    let is_not_of = |x: ValueId, of: ValueId| b.def_of::<arith::XOrI>(x).is_some_and(|n| b[n].operands()[0] == of && b.const_int(b[n].operands()[1]).is_some_and(ApInt::is_one));
    if is_not_of(nc, pc) || is_not_of(pc, nc) {
        next_else = b.entry(next, 0);
        if has_else(next) {
            next_then = b.entry(next, 1);
        }
    }
    if next_then.is_none() && next_else.is_none() {
        return false;
    }
    let then_yield = b.region_terminator(prev, 0).expect("yield");
    let prev_then_vals = b[then_yield].operands();
    let prev_else_vals = if has_else(prev) { b[b.region_terminator(prev, 1).expect("yield")].operands() } else { crate::Ids::new() };
    let then_region = next_then.and_then(|blk| b[blk].parent);
    let else_region = next_else.and_then(|blk| b[blk].parent);
    for (i, r) in b[prev].results.clone().into_iter().enumerate() {
        let Some(&ev) = prev_else_vals.get(i) else { continue };
        for u in rw.body[r].uses.clone().into_iter().rev() {
            let Some(ur) = rw.body.op_region(u.op) else { continue };
            if then_region.is_some_and(|t| rw.body.region_encloses(t, ur)) {
                rw.modify(u.op, |body| body.set_operand(u.op, u.index as usize, prev_then_vals[i]));
            } else if else_region.is_some_and(|e| rw.body.region_encloses(e, ur)) {
                rw.modify(u.op, |body| body.set_operand(u.op, u.index as usize, ev));
            }
        }
    }
    let b = &*rw.body;
    let mut types = b.types(&b[prev].results);
    types.extend(b.types(&b[next].results));
    let loc = b[next].loc();
    rw.set_before(next);
    let (then_region, else_region) = (rw.new_region(), rw.new_region());
    let combined = rw.emit_with(alloc::boxed::Box::new(scf_hand::If { condition: pc, then_region, else_region, condition_ty: Type::I1, results: types.clone(), ..Default::default() }), |body, n| {
        body[n].set_loc(loc);
        body.add_region(n);
        body.add_region(n);
    });
    let (ct, ce) = (rw.body[combined].regions()[0], rw.body[combined].regions()[1]);
    let (pt, pe) = (rw.body[prev].regions()[0], rw.body[prev].regions()[1]);
    rw.inline_region_before(pt, ct, None);
    if let Some(nt) = next_then {
        let cblk = rw.body[ct].blocks[0];
        let y1 = rw.body.last_op(cblk).expect("yield");
        let y2 = rw.body.last_op(nt).expect("yield");
        rw.merge_blocks(nt, cblk, &[]);
        let mut vals = rw.body[y1].operands();
        vals.extend(rw.body[y2].operands());
        rw.yield_at_end(cblk, &vals);
        rw.erase_op(y1);
        rw.erase_op(y2);
    }
    rw.inline_region_before(pe, ce, None);
    if let Some(ne) = next_else {
        if rw.body[ce].blocks.is_empty() {
            let r = rw.body[ne].parent.expect("in region");
            rw.inline_region_before(r, ce, None);
        } else {
            let cblk = rw.body[ce].blocks[0];
            let y1 = rw.body.last_op(cblk).expect("yield");
            let y2 = rw.body.last_op(ne).expect("yield");
            rw.merge_blocks(ne, cblk, &[]);
            let mut vals = rw.body[y1].operands();
            vals.extend(rw.body[y2].operands());
            rw.yield_at_end(cblk, &vals);
            rw.erase_op(y1);
            rw.erase_op(y2);
        }
    }
    let n_prev = rw.body[prev].results.len();
    let all = rw.body[combined].results.clone();
    rw.replace_op(prev, &all[..n_prev]);
    rw.replace_op(next, &all[n_prev..]);
    true
}

fn combine_nested_ifs(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    let b = &*rw.body;
    let then_blk = b.entry(op, 0).expect("then");
    if b.len_ops(then_blk) != 2 {
        return false;
    }
    let else_blk = b.entry(op, 1);
    if else_blk.is_some_and(|e| b.len_ops(e) != 1) {
        return false;
    }
    let nested = b.first_op(then_blk).expect("an op in the block");
    if !b[nested].is::<scf_hand::If>() {
        return false;
    }
    let nested_else = b.entry(nested, 1);
    if nested_else.is_some_and(|e| b.len_ops(e) != 1) {
        return false;
    }
    let mut then_yield = b[b.region_terminator(op, 0).expect("yield")].operands();
    let else_yield = if else_blk.is_some() { b[b.region_terminator(op, 1).expect("yield")].operands() } else { crate::Ids::new() };
    let then_region = b[op].regions()[0];
    let mut upgrade = Vec::new();
    for i in 0..then_yield.len() {
        let v = then_yield[i];
        if b.def_op(v) == Some(nested) {
            let k = match b[v].def {
                crate::Def::Result(_, k) => k as usize,
                _ => unreachable!(),
            };
            let Some(ney) = b.region_terminator(nested, 1) else { return false };
            if else_yield.get(i) != Some(&b[ney].operands()[k]) {
                return false;
            }
            then_yield[i] = b[b.region_terminator(nested, 0).expect("yield")].operands()[k];
            continue;
        }
        if b.value_block(v).and_then(|blk| b[blk].parent) == Some(then_region) {
            return false;
        }
        upgrade.push(i);
    }
    let (c1, c2) = (b[op].operands()[0], b[nested].operands()[0]);
    let types = b.types(&b[op].results);
    let loc = b[op].loc();
    let nested_then = b.entry(nested, 0).expect("then");
    rw.set_before(op);
    let and = rw.emit(arith::AndI { lhs: c1, rhs: c2, result: Type::I1, ..Default::default() });
    rw.body[and].set_loc(loc.clone());
    let cond = rw.body[and].results[0];
    let (then_region, else_region) = (rw.new_region(), rw.new_region());
    let new = rw.emit_with(alloc::boxed::Box::new(scf_hand::If { condition: cond, then_region, else_region, condition_ty: Type::I1, results: types.clone(), ..Default::default() }), |body, n| {
        body[n].set_loc(loc);
        body.add_region(n);
        body.add_region(n);
    });
    let nt = rw.body[new].regions()[0];
    let new_then = rw.create_block(nt, &[]);
    let mut results = rw.body[new].results.clone();
    rw.set_before(new);
    for i in upgrade {
        let ty = rw.body[then_yield[i]].ty.clone();
        let s = rw.emit(arith::Select { condition: c1, true_value: then_yield[i], false_value: else_yield[i], condition_ty: rw.body[c1].ty.clone(), result: ty, ..Default::default() });
        results[i] = rw.body[s].results[0];
    }
    rw.merge_blocks(nested_then, new_then, &[]);
    let old_yield = rw.body.last_op(new_then).expect("yield");
    rw.set_end(new_then);
    { let o_: &[ValueId] = &then_yield; rw.replace_by(old_yield, scf::YieldOp { results: o_[0..].to_vec(), results_ty: rw.body.types(&o_[0..]), ..Default::default() }) };
    if !else_yield.is_empty() {
        let ne = rw.body[new].regions()[1];
        let blk = rw.create_block(ne, &[]);
        rw.yield_at_end(blk, &else_yield);
    }
    rw.replace_op(op, &results);
    true
}

fn align_before_args(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    let b = &*rw.body;
    let before = b.entry(op, 0).expect("before");
    let term = b.region_terminator(op, 0).expect("condition");
    let before_args = b[before].args.clone();
    let term_args: Vec<ValueId> = b[term].operands()[1..].to_vec();
    if before_args[..] == term_args[..] {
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
    let cond = b[term].operands()[0];
    rw.set_before(term);
    let mut ops = vec![cond];
    ops.extend(&before_args);
    { let o_: &[ValueId] = &ops; rw.replace_by(term, scf::ConditionOp { condition: o_[0], args: o_[1..].to_vec(), condition_ty: Type::I1, args_ty: rw.body.types(&o_[1..]), ..Default::default() }) };
    let b = &*rw.body;
    let after = b.entry(op, 1).expect("after");
    let mut types = vec![Type::Index; before_args.len()];
    for (i, j) in mapping.iter().enumerate() {
        types[*j] = b[b[op].results[i]].ty.clone();
    }
    let inits = b[op].operands();
    let init_types = b.types(&inits);
    let after_types = types.clone();
    rw.set_before(op);
    let (before_region, after_region) = (rw.new_region(), rw.new_region());
    let new = rw.emit_with(alloc::boxed::Box::new(scf_hand::While { inits: inits.to_vec(), before: before_region, after: after_region, inits_ty: init_types.clone(), results: types.clone(), ..Default::default() }), |body, n| {
        let r0 = body.add_region(n);
        let args: Vec<_> = init_types.iter().map(|t| (t.clone(), None)).collect();
        body.add_block(r0, &args);
        let r1 = body.add_region(n);
        let args: Vec<_> = after_types.iter().map(|t| (t.clone(), None)).collect();
        body.add_block(r1, &args);
    });
    let (nb, na) = (rw.body.entry(new, 0).expect("before"), rw.body.entry(new, 1).expect("after"));
    let mut results = vec![rw.body[new].results[0]; before_args.len()];
    let mut after_args = results.clone();
    for (i, j) in mapping.iter().enumerate() {
        results[i] = rw.body[new].results[*j];
        after_args[i] = rw.body[na].args[*j];
    }
    let nb_args = rw.body[nb].args.clone();
    let first_b = rw.body.first_op(nb);
    rw.inline_block_before(before, nb, first_b, &nb_args);
    let first_a = rw.body.first_op(na);
    rw.inline_block_before(after, na, first_a, &after_args);
    rw.replace_op(op, &results);
    true
}

fn while_move_if_down(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    let b = &*rw.body;
    let cond_op = b.region_terminator(op, 0).expect("condition");
    let Some(if_op) = b.prev_op(cond_op) else { return false };
    if !b[if_op].is::<scf_hand::If>() || b[if_op].operands()[0] != b[cond_op].operands()[0] {
        return false;
    }
    if b.entry(if_op, 1).is_some_and(|e| b.len_ops(e) != 1) {
        return false;
    }
    let after = b.entry(op, 1).expect("after");
    let args: Vec<ValueId> = b[cond_op].operands()[1..].to_vec();
    for (idx, a) in args.iter().enumerate() {
        let ib = &*rw.body;
        if let Some(k) = ib[if_op].results.iter().position(|r| r == a) {
            let then_v = ib[ib.region_terminator(if_op, 0).expect("yield")].operands()[k];
            let else_v = ib[ib.region_terminator(if_op, 1).expect("yield")].operands()[k];
            let (res, aarg) = (ib[if_op].results[k], ib[after].args[idx]);
            rw.replace_all_uses(res, else_v);
            rw.replace_all_uses(aarg, then_v);
        }
    }
    let b = &*rw.body;
    let then_r = b[if_op].regions()[0];
    let before_r = b[op].regions()[0];
    let mut extra: Vec<ValueId> = Vec::new();
    for o in b.ops_in(if_op).into_iter().skip(1) {
        if !b.op_region(o).is_some_and(|r| b.region_encloses(then_r, r)) {
            continue;
        }
        for v in &b[o].operands() {
            if b.value_block(*v).and_then(|blk| b[blk].parent) == Some(before_r) && !extra.contains(v) {
                extra.push(*v);
            }
        }
    }
    let extra_types = b.types(&extra);
    let mut types = b.types(&b[op].results);
    types.extend(extra_types.clone());
    let inits = b[op].operands();
    let init_types = b.types(&inits);
    rw.set_before(op);
    let (before_region, after_region) = (rw.new_region(), rw.new_region());
    let new = rw.emit_with(alloc::boxed::Box::new(scf_hand::While { inits: inits.to_vec(), before: before_region, after: after_region, inits_ty: init_types, results: types.clone(), ..Default::default() }), |body, n| {
        body.add_region(n);
        body.add_region(n);
    });
    let (r0, r1) = (rw.body[op].regions()[0], rw.body[op].regions()[1]);
    let (n0, n1) = (rw.body[new].regions()[0], rw.body[new].regions()[1]);
    rw.modify(new, |_| {});
    rw.take_body(n0, r0);
    rw.take_body(n1, r1);
    let new_after = rw.body[n1].blocks[0];
    let added: Vec<ValueId> = extra_types.into_iter().map(|t| rw.body.add_arg(new_after, t)).collect();
    let mut cops = rw.body[cond_op].operands();
    cops.extend(extra.iter().copied());
    rw.modify(cond_op, |body| body.set_operands(cond_op, cops));
    for (v, a) in extra.iter().zip(&added) {
        rw.replace_uses_if(*v, *a, |body, u| body.op_region(u.op).is_some_and(|r| body.region_encloses(then_r, r)));
    }
    let then_y = rw.body.region_terminator(if_op, 0).expect("yield");
    rw.erase_op(then_y);
    let then_blk = rw.body.entry(if_op, 0).expect("then");
    let first = rw.body.first_op(new_after);
    rw.inline_block_before(then_blk, new_after, first, &[]);
    rw.erase_op(if_op);
    let n = rw.body[op].results.len();
    let res = rw.body[new].results[..n].to_vec();
    rw.replace_op(op, &res);
    true
}

fn parallel_single_or_zero(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    let b = &*rw.body;
    let segs = b[op].operand_segments();
    if segs.is_empty() {
        return false;
    }
    let n = segs[0];
    let ops = b[op].operands();
    let (lbs, ubs, steps, inits) = (&ops[..n], &ops[n..2 * n], &ops[2 * n..3 * n], &ops[3 * n..]);
    let body_blk = b.entry(op, 0).expect("body");
    let ivs = b[body_blk].args.clone();
    let mut map = Mapping::default();
    let (mut nl, mut nu, mut ns) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..n {
        match b.const_trip_count(Ofr::V(lbs[i]), Ofr::V(ubs[i]), Ofr::V(steps[i]), true) {
            Some(t) if t.is_zero() => {
                let inits = inits.to_vec();
                rw.replace_op(op, &inits);
                return true;
            }
            Some(t) if t.signed() == 1 => {
                map.map(ivs[i], lbs[i]);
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
        let mut results = Vec::new();
        let ops_in_body = rw.body.block_ops(body_blk);
        let (reduce, others) = ops_in_body.split_last().expect("terminator");
        for o in others {
            rw.clone(*o, &mut map);
        }
        let reduce_ops = rw.body[*reduce].operands();
        for (i, r) in rw.body[*reduce].regions().into_iter().enumerate() {
            let blk = rw.body[r].blocks[0];
            let (a0, a1) = (rw.body[blk].args[0], rw.body[blk].args[1]);
            map.map(a0, inits[results.len()]);
            map.map(a1, map.get(reduce_ops[i]));
            let rops = rw.body.block_ops(blk);
            let (ret, body_ops) = rops.split_last().expect("terminator");
            for o in body_ops {
                rw.clone(*o, &mut map);
            }
            results.push(map.get(rw.body[*ret].operands()[0]));
        }
        rw.replace_op(op, &results);
        return true;
    }
    let types = rw.body.types(&rw.body[op].results.clone());
    let region = rw.new_region();
    let init_types = rw.body.types(&inits);
    let new = rw.emit_with(alloc::boxed::Box::new(scf::ParallelOp { lower_bound: nl.clone(), upper_bound: nu.clone(), step: ns.clone(), init_vals: inits.to_vec(), region, lower_bound_ty: Type::Index, upper_bound_ty: Type::Index, step_ty: Type::Index, init_vals_ty: init_types, results: types.clone(), ..Default::default() }), |body, n| {
        body.add_region(n);
    });
    let (from, into) = (rw.body[op].regions()[0], rw.body[new].regions()[0]);
    rw.clone_region_before(from, into, None, &mut map);
    let res = rw.body[new].results.clone();
    rw.replace_op(op, &res);
    true
}

fn merge_nested_parallel(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    let b = &*rw.body;
    let outer = b.entry(op, 0).expect("body");
    if b.len_ops(outer) != 2 {
        return false;
    }
    let inner = b.first_op(outer).expect("an op in the block");
    if !b[inner].is::<scf::ParallelOp>() {
        return false;
    }
    let seg = |o: OpId| b[o].operand_segments();
    let (so, si) = (seg(op), seg(inner));
    if so.len() != 4 || si.len() != 4 || so[3] != 0 || si[3] != 0 {
        return false;
    }
    let iops = &b[inner].operands();
    if b[outer].args.iter().any(|a| iops.contains(a)) {
        return false;
    }
    let (no, ni) = (so[0], si[0]);
    let oops = b[op].operands();
    let iops = iops.clone();
    let mut all = Vec::new();
    for g in 0..3 {
        all.extend(&oops[g * no..(g + 1) * no]);
        all.extend(&iops[g * ni..(g + 1) * ni]);
    }
    let inner_blk = b.entry(inner, 0).expect("body");
    let (oargs, iargs) = (b[outer].args.clone(), b[inner_blk].args.clone());
    let inner_ops: Vec<OpId> = b.block_ops(inner_blk)[..b.len_ops(inner_blk) - 1].to_vec();
    let k = no + ni;
    rw.set_before(op);
    let region = rw.new_region();
    let lists: [Vec<ValueId>; 3] = core::array::from_fn(|g| all[g * k..(g + 1) * k].to_vec());
    let [lbs, ubs, steps] = lists;
    let new = rw.emit_with(alloc::boxed::Box::new(scf::ParallelOp { lower_bound: lbs, upper_bound: ubs, step: steps, region, lower_bound_ty: Type::Index, upper_bound_ty: Type::Index, step_ty: Type::Index, ..Default::default() }), |body, n| {
        let r = body.add_region(n);
        let args: Vec<_> = (0..k).map(|_| (Type::Index, None)).collect();
        body.add_block(r, &args);
    });
    let nb = rw.body.entry(new, 0).expect("body");
    let nargs = rw.body[nb].args.clone();
    let mut map = Mapping::default();
    for (a, v) in oargs.iter().chain(&iargs).zip(&nargs) {
        map.map(*a, *v);
    }
    rw.set_end(nb);
    for o in inner_ops {
        rw.clone(o, &mut map);
    }
    rw.emit(scf::ReduceOp { ..Default::default() });
    rw.replace_op(op, &[]);
    true
}

/// The region branch patterns on the ops of a struct (its key)
pub struct RegionBranchPatterns(pub core::any::TypeId);

impl RegionBranchPatterns {
    fn defined_before(b: &Body<'_>, op: OpId, a: ValueId, input: ValueId) -> bool {
        let in_op = b.value_block(a).and_then(|blk| b[blk].parent).is_some_and(|r| b[r].parent == op);
        if !in_op {
            return true;
        }
        match (b[input].def, b[a].def) {
            (crate::Def::Result(..), _) => false,
            (crate::Def::Arg(bi, _), crate::Def::Arg(ba, _)) => bi == ba,
            _ => false,
        }
    }

    fn inputs_dead(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let map = rw.body.input_operands(op);
        let mut changed = false;
        for (value, _) in &map {
            if rw.body[*value].uses.is_empty() {
                continue;
            }
            let mut reach = Vec::new();
            let mut seen = BTreeSet::new();
            let mut work = vec![*value];
            while let Some(next) = work.pop() {
                match map.iter().find(|(i, _)| *i == next) {
                    None => {
                        if !reach.contains(&next) {
                            reach.push(next);
                        }
                    }
                    Some((_, operands)) => {
                        for (owner, idx) in operands {
                            let v = rw.body[*owner].operands()[*idx];
                            if seen.insert(v) {
                                work.push(v);
                            }
                        }
                    }
                }
            }
            let [only] = reach[..] else { continue };
            if !Self::defined_before(rw.body, op, only, *value) {
                continue;
            }
            rw.replace_all_uses(*value, only);
            changed = true;
        }
        changed
    }

    fn duplicate_inputs(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let map = rw.body.input_operands(op);
        let number = |b: &Body<'_>, v: ValueId| match b[v].def {
            crate::Def::Result(_, i) | crate::Def::Arg(_, i) => i,
        };
        let mut inputs: Vec<ValueId> = map.iter().map(|e| e.0).collect();
        inputs.sort_by_key(|v| number(rw.body, *v));
        let owner = |b: &Body<'_>, v: ValueId| match b[v].def {
            crate::Def::Result(o, _) => (0usize, o.raw()),
            crate::Def::Arg(blk, _) => (1, blk.raw()),
        };
        let mut changed = false;
        for i in 0..inputs.len() {
            for j in i + 1..inputs.len() {
                let (x, y) = (inputs[i], inputs[j]);
                if rw.body[y].uses.is_empty() || owner(rw.body, x) != owner(rw.body, y) {
                    continue;
                }
                let ops_of = |v: ValueId| -> Vec<(OpId, ValueId)> {
                    let mut out: Vec<_> = map.iter().find(|e| e.0 == v).map(|e| e.1.iter().map(|(o, k)| (*o, rw.body[*o].operands()[*k])).collect()).unwrap_or_default();
                    out.sort_by_key(|p| p.0);
                    out
                };
                if ops_of(x) == ops_of(y) {
                    rw.replace_all_uses(y, x);
                    changed = true;
                }
            }
        }
        changed
    }

    fn dead_inputs(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let pairs = rw.body.operand_inputs(op);
        let mut classes: Vec<Vec<ValueId>> = Vec::new();
        for (_, inputs) in &pairs {
            let mut merged: Vec<ValueId> = Vec::new();
            let mut keep = Vec::new();
            for c in classes.drain(..) {
                if c.iter().any(|v| inputs.contains(v)) {
                    merged.extend(c);
                } else {
                    keep.push(c);
                }
            }
            for v in inputs {
                if !merged.contains(v) {
                    merged.push(*v);
                }
            }
            keep.push(merged);
            classes = keep;
        }
        let b = &*rw.body;
        let dead: Vec<ValueId> = classes.into_iter().filter(|c| c.iter().all(|v| b[*v].uses.is_empty())).flatten().collect();
        if dead.is_empty() {
            return false;
        }
        let inverse = b.input_operands(op);
        let mut operands: Vec<(OpId, Vec<usize>)> = Vec::new();
        for v in &dead {
            for (owner, idx) in inverse.iter().find(|e| e.0 == *v).map(|e| e.1.clone()).unwrap_or_default() {
                match operands.iter_mut().find(|e| e.0 == owner) {
                    Some(e) => e.1.push(idx),
                    None => operands.push((owner, vec![idx])),
                }
            }
        }
        // The op's own operands go when it is made again, with its results
        let mut own: Vec<usize> = Vec::new();
        for (owner, idxs) in operands {
            if owner == op {
                own = idxs;
            } else {
                rw.modify(owner, |body| body.erase_operands(owner, &idxs));
            }
        }
        let mut args: Vec<(BlockId, Vec<usize>)> = Vec::new();
        let mut results = Vec::new();
        for v in &dead {
            match rw.body[*v].def {
                crate::Def::Arg(blk, i) => match args.iter_mut().find(|e| e.0 == blk) {
                    Some(e) => e.1.push(i as usize),
                    None => args.push((blk, vec![i as usize])),
                },
                crate::Def::Result(_, i) => results.push(i as usize),
            }
        }
        for (blk, mut idxs) in args {
            idxs.sort_unstable();
            let owner = rw.body.block_owner(blk).expect("in op");
            rw.modify(owner, |body| idxs.iter().rev().for_each(|i| body.erase_arg(blk, *i)));
        }
        if !results.is_empty() || !own.is_empty() {
            let kept: Vec<ValueId> = rw.body[op].operands().iter().enumerate().filter(|(i, _)| !own.contains(i)).map(|(_, v)| *v).collect();
            rw.remake_op(op, &kept, &results);
        }
        true
    }
}

impl crate::Pattern for RegionBranchPatterns {
    fn name(&self) -> &str {
        "RegionBranchOpInterfacePatterns"
    }

    fn root(&self) -> Option<core::any::TypeId> {
        Some(self.0)
    }

    fn rewrite(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        Self::inputs_dead(rw, op) || Self::duplicate_inputs(rw, op) || Self::dead_inputs(rw, op)
    }
}

/// Inlining the regions of the ops of a struct (its key)
pub struct InlineRegionBranch(pub core::any::TypeId);

impl InlineRegionBranch {
    fn constants<'a>(b: &Body<'a>, op: OpId) -> Vec<Option<Attribute<'a>>> {
        b[op].operands().iter().map(|v| b.constant_of(*v)).collect()
    }

    fn path(b: &Body<'_>, op: OpId) -> Option<Vec<(Succ, Vec<ValueId>, Option<OpId>)>> {
        let mut out = Vec::new();
        let mut visited = BTreeSet::new();
        let mut succs = b.entry_successors(op, &Self::constants(b, op));
        loop {
            let [(s, inputs)] = <[_; 1]>::try_from(succs).ok()?;
            let Succ::Region(i) = s else {
                out.push((s, inputs, None));
                return Some(out);
            };
            let region = b[op].regions()[i];
            let [block] = b[region].blocks[..] else { return None };
            if !visited.insert(i) {
                return None;
            }
            let t = b.last_op(block)?;
            if !b.is_region_terminator(t) {
                return None;
            }
            out.push((s, inputs, Some(t)));
            succs = b.terminator_successors(op, t, &Self::constants(b, t));
        }
    }

    fn non_input(b: &Body<'_>, op: OpId) -> Option<ValueId> {
        (b[op].is::<scf_hand::For>()).then(|| b[op].operands()[0])
    }
}

impl crate::Pattern for InlineRegionBranch {
    fn name(&self) -> &str {
        "InlineRegionBranchOp"
    }

    fn root(&self) -> Option<core::any::TypeId> {
        Some(self.0)
    }

    fn rewrite(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let b = &*rw.body;
        if b[op].is::<scf_hand::ExecuteRegion>() && b[op].get("no_inline").is_some() {
            return false;
        }
        if !b.has(op, mlirformat::Trait::HasRecursiveMemoryEffects) {
            return false;
        }
        let Some(path) = Self::path(b, op) else { return false };
        let first_input = |b: &Body<'_>, inputs: &[ValueId]| inputs.first().map_or(0, |v| match b[*v].def {
            crate::Def::Arg(_, i) | crate::Def::Result(_, i) => i as usize,
        });
        for (s, inputs, _) in &path {
            if let Succ::Region(i) = s {
                let args = b.region_args(op, *i, 0).len();
                if (first_input(b, inputs) > 0 || inputs.len() < args) && Self::non_input(b, op).is_none() {
                    return false;
                }
            }
        }
        let mut from = Point::Parent;
        for (s, inputs, t) in path {
            let b = &*rw.body;
            let operands: Vec<ValueId> = b.forwarded(op, from, s).into_iter().map(|(o, i)| b[o].operands()[i]).collect();
            let Succ::Region(i) = s else {
                rw.replace_op(op, &operands);
                return true;
            };
            let block = b[b[op].regions()[i]].blocks[0];
            let first = first_input(b, &inputs);
            let filler = Self::non_input(b, op);
            let n = b[block].args.len();
            let mut repl: Vec<ValueId> = (0..first).filter_map(|_| filler).collect();
            repl.extend(operands.iter().copied());
            repl.extend((repl.len()..n).filter_map(|_| filler));
            let t = t.expect("a region's terminator");
            let parent = b[op].parent.expect("placed");
            rw.inline_block_before(block, parent, Some(op), &repl);
            from = Point::Terminator(t);
            rw.erase_op(t);
        }
        unreachable!("a path ends at the parent")
    }
}

crate::patterns::canonicalize::op_folds!(implement_folds, ScfCanon::fold; scf_hand::If => ());

impl ScfCanon {
    /// Folds an `scf.if` on the negation of a condition into one on the condition, its regions swapped
    fn fold<'a>(b: &mut Body<'a>, op: OpId, _: &[Option<mlirformat::Attribute<'a>>], _: ()) -> Fold<'a> {
        let (then_r, else_r) = (b[op].regions()[0], b[op].regions()[1]);
        if b[else_r].blocks.is_empty() {
            return Fold::Failed;
        }
        let Some(xor) = b.def_of::<arith::XOrI>(b[op].operands()[0]) else { return Fold::Failed };
        if !b.constant_of(b[xor].operands()[1]).and_then(|a| Const::try_from(&a).ok()).and_then(|c| c.as_int()).is_some_and(ApInt::is_one) {
            return Fold::Failed;
        }
        let lhs = b[xor].operands()[0];
        b.set_operand(op, 0, lhs);
        let (tb, eb) = (core::mem::take(&mut b[then_r].blocks), core::mem::take(&mut b[else_r].blocks));
        for blk in &tb {
            b[*blk].parent = Some(else_r);
        }
        for blk in &eb {
            b[*blk].parent = Some(then_r);
        }
        b[then_r].blocks = eb;
        b[else_r].blocks = tb;
        Fold::InPlace
    }

    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(MultiBlockExecuteInliner).add(RegionBranchPatterns(crate::op_key!(scf_hand::ExecuteRegion))).add(InlineRegionBranch(crate::op_key!(scf_hand::ExecuteRegion)));
        set.add(ForOpTensorCastFolder).add(RegionBranchPatterns(crate::op_key!(scf_hand::For))).add(InlineRegionBranch(crate::op_key!(scf_hand::For)));
        set.add(CombineIfs).add(CombineNestedIfs).add(ConditionPropagation).add(ConvertTrivialIfToSelect).add(RemoveEmptyElseBranch).add(ReplaceIfYieldWithConditionOrValue).add(RegionBranchPatterns(crate::op_key!(scf_hand::If))).add(InlineRegionBranch(crate::op_key!(scf_hand::If)));
        set.add(ParallelOpSingleOrZeroIterationDimsFolder).add(MergeNestedParallelLoops);
        set.add(WhileConditionTruth).add(WhileCmpCond).add(WhileOpAlignBeforeArgs).add(WhileMoveIfDown).add(RegionBranchPatterns(crate::op_key!(scf_hand::While))).add(InlineRegionBranch(crate::op_key!(scf_hand::While)));
        set.add(RegionBranchPatterns(crate::op_key!(scf_hand::IndexSwitch))).add(InlineRegionBranch(crate::op_key!(scf_hand::IndexSwitch)));
        super::forall::ForallCanon::canonicalization(set);
    }
}

// ---- moved here as it was from another legacy file of the dialect, to port onto SSA<O> ----

use crate::patterns::slice::ofr_fold_list;
use crate::patterns::slice::ofr_mixed;
use mlirformat::interfaces::types::Ofr;
use alloc::vec::Vec;
use mlirformat::tensor;

use mlirformat::{scf, Attribute, Type};

use crate::{Body, BlockId, Mapping, OpId, Rewriter, ValueId};

const BOUND_ATTRS: [&str; 3] = ["staticLowerBound", "staticUpperBound", "staticStep"];

struct Forall {
    bounds: [Vec<Ofr>; 3],
    outputs: Vec<ValueId>,
    block: BlockId,
}

impl Forall {
    fn rank(&self) -> usize {
        self.bounds[0].len()
    }

    fn args<'b>(&self, b: &'b Body<'_>) -> (&'b [ValueId], &'b [ValueId]) {
        b[self.block].args.split_at(self.rank())
    }

    fn combining(b: &Body<'_>, arg: ValueId) -> Vec<OpId> {
        b[arg].uses.iter().map(|u| u.op).filter(|o| b[*o].is::<tensor::ParallelInsertSliceOp>()).collect()
    }

    /// An `scf.forall` over `bounds` sharing `outputs`, of body `region`
    fn op<'a>(b: &Body<'a>, bounds: &[Vec<Ofr>; 3], outputs: &[ValueId], mapping: Option<Attribute<'a>>, region: crate::RegionId) -> scf::ForallOp<'a> {
        let [(lb, slb), (ub, sub), (st, sst)] = bounds.clone().map(|x| crate::patterns::slice::ofr_parts(&x));
        let types = b.types(outputs);
        scf::ForallOp { dynamic_lower_bound: lb, dynamic_upper_bound: ub, dynamic_step: st, outputs: outputs.to_vec(), static_lower_bound: slb, static_upper_bound: sub, static_step: sst, mapping, region, dynamic_lower_bound_ty: Type::Index, dynamic_upper_bound_ty: Type::Index, dynamic_step_ty: Type::Index, outputs_ty: types.clone(), results: types, ..Default::default() }
    }
}

impl Body<'_> {
    /// `scf.forall` `op`'s mixed bounds, shared outputs and body block
    fn forall(&self, op: OpId) -> Forall {
        use crate::view_like::statics;
        let f = self[op].typed::<scf::ForallOp>().expect("an scf.forall");
        let bounds = [
            ofr_mixed(&statics(&f.static_lower_bound), &f.dynamic_lower_bound),
            ofr_mixed(&statics(&f.static_upper_bound), &f.dynamic_upper_bound),
            ofr_mixed(&statics(&f.static_step), &f.dynamic_step),
        ];
        Forall { bounds, outputs: f.outputs.clone(), block: self[f.region].blocks[0] }
    }
}

pub struct ForallCanon;


impl ForallCanon {
    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(DimOfForallOp).add(FoldTensorCastOfOutputIntoForallOp).add(ForallOpControlOperandsFolder).add(ForallOpIterArgsFolder).add(ForallOpSingleOrZeroIterationDimsFolder).add(ForallOpReplaceConstantInductionVar);
    }

    fn promote(rw: &mut Rewriter<'_, '_>, op: OpId) {
        let f = rw.body.forall(op);
        rw.set_before(op);
        let mut args: Vec<ValueId> = f.bounds[0].iter().map(|lb| rw.value_of(*lb)).collect();
        args.extend_from_slice(&f.outputs);
        let term = rw.body.last_op(f.block).expect("a terminator");
        let parent = rw.body[op].parent.expect("placed");
        rw.inline_block_before(f.block, parent, Some(op), &args);
        rw.set_after(op);
        let loc = rw.body[op].loc();
        let inner = rw.body[rw.body[term].regions()[0]].blocks[0];
        let mut results = Vec::new();
        for y in rw.body.block_ops(inner) {
            if !rw.body[y].is::<tensor::ParallelInsertSliceOp>() {
                continue;
            }
            let p = rw.body[y].typed::<tensor::ParallelInsertSliceOp>().expect("a parallel_insert_slice").clone();
            let s = rw.emit(tensor::InsertSliceOp { source: p.source, dest: p.dest, offsets: p.offsets, sizes: p.sizes, strides: p.strides, static_offsets: p.static_offsets, static_sizes: p.static_sizes, static_strides: p.static_strides, source_ty: p.source_ty, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: p.dest_ty, ..Default::default() });
            rw.body[s].set_loc(loc.clone());
            results.push(rw.body[s].results[0]);
        }
        let old = rw.body[op].results.to_vec();
        for (r, n) in old.iter().zip(&results) {
            rw.replace_all_uses(*r, *n);
        }
        rw.erase_op(term);
        rw.erase_op(op);
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::DimOp)]
    fn dim_of_forall_op<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: tensor::DimOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let Some(forall) = b.def_of::<scf::ForallOp>(src) else { return false };
        let crate::Def::Result(_, i) = b[src].def else { return false };
        let out = b.forall(forall).outputs[i as usize];
        rw.modify(op, |body| body.set_operand(op, 0, out));
        true
    }
