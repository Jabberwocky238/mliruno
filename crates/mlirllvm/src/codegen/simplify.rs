//! The clean-ups of LLVM's middle end that a function straight from `mem2reg` still needs
//! before code generation, done here on the legalized `llvm` dialect at `O1` and up:
//!
//! - a branch on a block argument that one of the block's predecessors passes as a constant or
//!   computes itself, taken in that predecessor (`JumpThreading`, `SimplifyCFG`'s
//!   `FoldCondBranchOnValueKnownInPredecessor`): `a && b` in a loop condition becomes two
//!   compare-and-branches rather than a `phi i1` and a branch on it;
//! - a load of what a dominating load read or a dominating store wrote, with no write to memory
//!   on any path between, replaced by that value (`GVN`'s / `EarlyCSE`'s load forwarding);
//! - a compare of two values extended the same way, or of one and a constant that fits, made on
//!   the narrow values (`InstCombine`'s `foldICmpWithZextOrSext`).

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use mlirformat::{Attribute, Type, llvm};

use super::prep::{Cfg, Licm, int_constant};
use crate::{BlockId, Body, OpId, ValueId};

/// All three, on the function `f`.
pub fn run(body: &mut Body<'_>, f: OpId) {
    merge_blocks(body, f);
    thread_branches(body, f);
    forward_loads(body, f);
    narrow_compares(body, f);
    if_convert(body, f);
    merge_blocks(body, f);
}

/// A block that does nothing but branch on one of its arguments, each predecessor that knows
/// the argument made to branch on it itself: a jump to it passing a value `v` becomes a branch
/// on `v`, a conditional branch's edge passing a constant goes straight to the destination it
/// picks. The block goes once nothing jumps to it.
fn thread_branches(body: &mut Body<'_>, f: OpId) {
    let region = body[f].regions()[0];
    for _ in 0..4 {
        let mut changed = false;
        let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        for &b in blocks.iter().skip(1) {
            let ops = body.block_ops(b);
            let [cb] = ops[..] else { continue };
            let Some(c) = body[cb].typed::<llvm::CondBrOp>() else { continue };
            let args: Vec<ValueId> = body[b].args.iter().copied().collect();
            let Some(k) = args.iter().position(|&a| a == c.condition) else { continue };
            if c.true_dest == b || c.false_dest == b || args.iter().any(|&a| body[a].uses.iter().any(|u| u.op != cb)) {
                continue;
            }
            let (t, e) = (c.true_dest, c.false_dest);
            let (t_ops, e_ops) = (c.true_dest_operands.clone(), c.false_dest_operands.clone());
            // where an edge into `b` passing `passed` goes instead, if `passed` says: the
            // destination and what it then passes
            let pick = |body: &Body<'_>, passed: &[ValueId]| -> Option<(BlockId, Vec<ValueId>)> {
                let bit = int_constant(body, passed[k])? & 1;
                let map = |v: &ValueId| args.iter().position(|a| a == v).map_or(*v, |i| passed[i]);
                Some(if bit == 1 { (t, t_ops.iter().map(map).collect()) } else { (e, e_ops.iter().map(map).collect()) })
            };
            for &p in &blocks {
                if p == b {
                    continue;
                }
                let Some(&term) = body.block_ops(p).last() else { continue };
                let new: alloc::boxed::Box<dyn mlirformat::Op<'_> + '_> = if let Some(br) = body[term].typed::<llvm::BrOp>() {
                    if br.dest != b {
                        continue;
                    }
                    let passed = br.dest_operands.clone();
                    let loop_annotation = br.loop_annotation.clone();
                    match pick(body, &passed) {
                        Some((d, ops)) => jump(body, d, ops, loop_annotation),
                        None => {
                            let map = |v: &ValueId| args.iter().position(|a| a == v).map_or(*v, |i| passed[i]);
                            branch(body, passed[k], (t, t_ops.iter().map(map).collect()), (e, e_ops.iter().map(map).collect()), loop_annotation)
                        }
                    }
                } else if let Some(cbp) = body[term].typed::<llvm::CondBrOp>() {
                    let mut edges = [(cbp.true_dest, cbp.true_dest_operands.clone()), (cbp.false_dest, cbp.false_dest_operands.clone())];
                    let (cond, loop_annotation) = (cbp.condition, cbp.loop_annotation.clone());
                    let mut any = false;
                    for edge in &mut edges {
                        if edge.0 == b
                            && let Some(to) = pick(body, &edge.1)
                        {
                            *edge = to;
                            any = true;
                        }
                    }
                    if !any {
                        continue;
                    }
                    let [te, fe] = edges;
                    branch(body, cond, te, fe, loop_annotation)
                } else {
                    continue;
                };
                body.erase(term);
                let id = body.create_op_for(p, new);
                body.insert(id, p, None);
                changed = true;
            }
            // nothing jumps to `b` any more: out of the region
            let targets: BTreeSet<BlockId> = body[region].blocks.iter().filter_map(|&x| body.block_ops(x).last().copied()).flat_map(|o| body[o].successors().iter().copied().collect::<Vec<_>>()).collect();
            if !targets.contains(&b) {
                body.erase(cb);
                let kept: Vec<BlockId> = body[region].blocks.iter().copied().filter(|&x| x != b).collect();
                body[region].blocks = kept.into();
            }
        }
        if !changed {
            break;
        }
    }
}

fn jump<'a>(body: &Body<'a>, dest: BlockId, ops: Vec<ValueId>, loop_annotation: Option<Attribute<'a>>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a> {
    let dest_operands_ty = ops.iter().map(|&v| body[v].ty.clone()).collect();
    alloc::boxed::Box::new(llvm::BrOp { dest, dest_operands: ops, dest_operands_ty, loop_annotation, ..Default::default() })
}

fn branch<'a>(body: &Body<'a>, condition: ValueId, (t, t_ops): (BlockId, Vec<ValueId>), (e, e_ops): (BlockId, Vec<ValueId>), loop_annotation: Option<Attribute<'a>>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a> {
    let tys = |ops: &[ValueId]| ops.iter().map(|&v| body[v].ty.clone()).collect::<Vec<_>>();
    alloc::boxed::Box::new(llvm::CondBrOp {
        condition,
        condition_ty: body[condition].ty.clone(),
        true_dest_operands_ty: tys(&t_ops),
        false_dest_operands_ty: tys(&e_ops),
        true_dest_operands: t_ops,
        false_dest_operands: e_ops,
        true_dest: t,
        false_dest: e,
        loop_annotation,
        ..Default::default()
    })
}

fn plain(ordering: Option<llvm::AtomicOrdering>) -> bool {
    matches!(ordering, None | Some(llvm::AtomicOrdering::NotAtomic))
}

/// Whether `op` may write memory (or order the accesses around it): what is not known not to.
fn writes(body: &Body<'_>, op: OpId) -> bool {
    if Licm::pure(body, op) {
        return false;
    }
    let d = &body[op];
    if let Some(l) = d.typed::<llvm::LoadOp>() {
        return l.volatile_ || !plain(l.ordering);
    }
    !(d.is::<llvm::BrOp>() || d.is::<llvm::CondBrOp>() || d.is::<llvm::SwitchOp>() || d.is::<llvm::ReturnOp>() || d.is::<llvm::UnreachableOp>() || d.is::<llvm::AllocaOp>())
}

/// The value a load of `ty` from `addr` after the ops `ops` (scanned from the last) would
/// read: `Ok(Some)` a load's or a store's, `Ok(None)` none there and nothing written, `Err`
/// a write first.
fn scan(body: &Body<'_>, ops: &[OpId], addr: ValueId, ty: &Type<'_>) -> Result<Option<ValueId>, ()> {
    for &o in ops.iter().rev() {
        let d = &body[o];
        if let Some(l) = d.typed::<llvm::LoadOp>()
            && l.addr == addr
            && !l.volatile_
            && plain(l.ordering)
            && l.res == *ty
        {
            return Ok(Some(d.results[0]));
        }
        if let Some(s) = d.typed::<llvm::StoreOp>()
            && s.addr == addr
            && !s.volatile_
            && plain(s.ordering)
            && s.value_ty == *ty
        {
            return Ok(Some(s.value));
        }
        if writes(body, o) {
            return Err(());
        }
    }
    Ok(None)
}

/// Each plain load whose value a dominating load or store already has, with nothing written on
/// any path from there, replaced by that value.
fn forward_loads(body: &mut Body<'_>, f: OpId) {
    let region = body[f].regions()[0];
    let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
    let cfg = Cfg::of(body, &blocks);
    let idom = Licm::dominators(&cfg.succs, &cfg.preds);
    let written: Vec<bool> = blocks.iter().map(|&b| body.block_ops(b).into_iter().any(|o| writes(body, o))).collect();
    for (i, &x) in blocks.iter().enumerate() {
        if idom[i].is_none() {
            continue;
        }
        // the block's ops before the one at hand, the loads replaced gone
        let mut before: Vec<OpId> = Vec::new();
        for l in body.block_ops(x) {
            let Some(ld) = body[l].typed::<llvm::LoadOp>() else {
                before.push(l);
                continue;
            };
            if ld.volatile_ || !plain(ld.ordering) {
                before.push(l);
                continue;
            }
            let (addr, ty) = (ld.addr, ld.res.clone());
            let found = match scan(body, &before, addr, &ty) {
                Ok(Some(v)) => Some(v),
                Err(()) => None,
                Ok(None) => up(body, &blocks, &cfg, &idom, &written, i, addr, &ty),
            };
            if let Some(v) = found {
                let r = body[l].results[0];
                body.replace_all_uses(r, v);
                body.erase(l);
            } else {
                before.push(l);
            }
        }
    }
}

/// [`forward_loads`]' search past the start of block `i`, up its dominators.
#[allow(clippy::too_many_arguments)]
fn up(body: &Body<'_>, blocks: &[BlockId], cfg: &Cfg, idom: &[Option<usize>], written: &[bool], mut cur: usize, addr: ValueId, ty: &Type<'_>) -> Option<ValueId> {
    for _ in 0..16 {
        let d = idom[cur].filter(|&d| d != cur)?;
        // the blocks on paths from `d` to `cur`: nothing written in any
        let mut seen = BTreeSet::new();
        let mut work: Vec<usize> = cfg.preds[cur].clone();
        while let Some(p) = work.pop() {
            if p == d || !seen.insert(p) {
                continue;
            }
            if written[p] || seen.len() > 64 {
                return None;
            }
            work.extend(cfg.preds[p].iter().copied());
        }
        match scan(body, &body.block_ops(blocks[d]), addr, ty) {
            Ok(Some(v)) => return Some(v),
            Err(()) => return None,
            Ok(None) => cur = d,
        }
    }
    None
}

/// `(kind, source)` of a `sext` (true) or `zext` (false).
fn extension(body: &Body<'_>, v: ValueId) -> Option<(bool, ValueId)> {
    let d = body.def_op(v)?;
    if let Some(s) = body[d].typed::<llvm::SExtOp>() {
        return Some((true, s.arg));
    }
    body[d].typed::<llvm::ZExtOp>().map(|z| (false, z.arg))
}

fn width(ty: &Type<'_>) -> Option<u32> {
    match ty {
        Type::Integer { width, .. } => u32::try_from(*width).ok(),
        _ => None,
    }
}

/// Compares of extended values made on the values before the extension.
fn narrow_compares(body: &mut Body<'_>, f: OpId) {
    use llvm::ICmpPredicate as P;
    let region = body[f].regions()[0];
    let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
    for b in blocks {
        for op in body.block_ops(b) {
            let Some(c) = body[op].typed::<llvm::ICmpOp>() else { continue };
            let (pred, lhs, rhs, res) = (c.predicate, c.lhs, c.rhs, c.res.clone());
            let Some(wide) = width(&c.lhs_ty) else { continue };
            // a `zext` keeps the unsigned order, a `sext` both
            let keeps = |signed: bool| signed || matches!(pred, P::Eq | P::Ne | P::Ult | P::Ule | P::Ugt | P::Uge);
            let (a, nb) = match (extension(body, lhs), extension(body, rhs)) {
                (Some((s, a)), Some((t, x))) if s == t && body[a].ty == body[x].ty && keeps(s) => (a, Ok(x)),
                (Some((s, a)), None) if keeps(s) => match int_constant(body, rhs) {
                    Some(k) => (a, Err((s, k))),
                    None => continue,
                },
                _ => continue,
            };
            let ty = body[a].ty.clone();
            let Some(n) = width(&ty) else { continue };
            if n >= wide || n == 0 {
                continue;
            }
            let x = match nb {
                Ok(x) => x,
                Err((signed, k)) => {
                    // the constant as the wide type reads it, and whether the narrow one holds it
                    let k = if wide >= 64 { k } else { k & ((1u64 << wide) - 1) };
                    let value: i128 = if signed {
                        let s = if wide >= 64 { k as i64 } else { ((k << (64 - wide)) as i64) >> (64 - wide) };
                        if s < -(1i64 << (n - 1)) || s >= 1i64 << (n - 1) {
                            continue;
                        }
                        i128::from(s)
                    } else {
                        if n < 64 && k >= 1u64 << n {
                            continue;
                        }
                        i128::from(k)
                    };
                    let id = body.create_op_for(b, alloc::boxed::Box::new(llvm::ConstantOp { value: Attribute::integer(value, ty.clone()), res: ty.clone(), ..Default::default() }));
                    let at = body.block_ops(b).iter().position(|&o| o == op).unwrap_or(0);
                    body.insert(id, b, Some(at));
                    body[id].results[0]
                }
            };
            let id = body.create_op_for(b, alloc::boxed::Box::new(llvm::ICmpOp { lhs: a, rhs: x, predicate: pred, lhs_ty: ty, res, ..Default::default() }));
            let at = body.block_ops(b).iter().position(|&o| o == op).unwrap_or(0);
            body.insert(id, b, Some(at));
            let old = body[op].results[0];
            let new = body[id].results[0];
            body.replace_all_uses(old, new);
            body.erase(op);
            for v in [lhs, rhs] {
                if body[v].uses.is_empty()
                    && let Some(d) = body.def_op(v)
                    && (body[d].is::<llvm::SExtOp>() || body[d].is::<llvm::ZExtOp>() || body[d].is::<llvm::ConstantOp>())
                {
                    body.erase(d);
                }
            }
        }
    }
}

/// Each compare used in other blocks than its own made anew in each of them, before the first
/// use there (`CodeGenPrepare::sinkCmpExpression`): a branch then tests flags set right before
/// it, never a boolean kept in a register across blocks.
pub fn sink_compares(body: &mut Body<'_>, f: OpId) {
    let region = body[f].regions()[0];
    let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
    for b in blocks {
        for op in body.block_ops(b) {
            if !(body[op].is::<llvm::ICmpOp>() || body[op].is::<llvm::FCmpOp>()) {
                continue;
            }
            let r = body[op].results[0];
            let users: Vec<OpId> = body[r].uses.iter().map(|u| u.op).collect();
            let mut made: alloc::collections::BTreeMap<BlockId, ValueId> = alloc::collections::BTreeMap::new();
            for u in users {
                let Some(ub) = body[u].parent else { continue };
                if ub == b {
                    continue;
                }
                let v = match made.get(&ub) {
                    Some(&v) => v,
                    None => {
                        let c = body.clone_op(op, &mut crate::Mapping::default());
                        let at = body.block_ops(ub).iter().position(|&o| o == u).unwrap_or(0);
                        body.insert(c, ub, Some(at));
                        let v = body[c].results[0];
                        made.insert(ub, v);
                        v
                    }
                };
                for k in 0..body[u].operands().len() {
                    if body[u].operands()[k] == r {
                        body.set_operand(u, k, v);
                    }
                }
            }
            if body[r].uses.is_empty() {
                body.erase(op);
            }
        }
    }
}

/// `while (*p) p++;` as `p += strlen(p)` (LLVM's `LoopIdiomRecognize`, `strlen`): the loop's
/// pointer starts where the bytes end, the loop then done in one round. The loop: a header
/// whose one argument `p` it loads a byte from and branches on the byte being zero, out of the
/// loop or to a latch that only steps `p` by one and jumps back. Its preheader ends in a jump
/// to the header alone. For a 64-bit `size_t`, never in `strlen` itself.
pub fn strlen_loops(body: &mut Body<'_>, f: OpId) {
    if body[f].get_str("sym_name").is_some_and(|n| n == "strlen") {
        return;
    }
    let region = body[f].regions()[0];
    let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
    let cfg = Cfg::of(body, &blocks);
    let loops: Vec<(usize, BTreeSet<usize>)> = cfg.loops.iter().map(|(&h, s)| (h, s.clone())).collect();
    for (h, set) in loops {
        if set.len() != 2 || cfg.preds[h].len() != 2 {
            continue;
        }
        let Some(&l) = set.iter().find(|&&x| x != h) else { continue };
        let Some(&pre) = cfg.preds[h].iter().find(|&&x| x != l) else { continue };
        let (hb, lb, pb) = (blocks[h], blocks[l], blocks[pre]);
        let [p] = body[hb].args.iter().copied().collect::<Vec<_>>()[..] else { continue };
        if body[p].ty != mlirformat::llvm_types::LlvmType::ptr() {
            continue;
        }
        // the header: the byte, its compare with zero, the branch
        let [ld, cmp, br] = body.block_ops(hb)[..] else { continue };
        let Some(load) = body[ld].typed::<llvm::LoadOp>() else { continue };
        if load.addr != p || load.volatile_ || !plain(load.ordering) || width(&load.res) != Some(8) {
            continue;
        }
        let byte = body[ld].results[0];
        let Some(c) = body[cmp].typed::<llvm::ICmpOp>() else { continue };
        if c.lhs != byte || int_constant(body, c.rhs) != Some(0) {
            continue;
        }
        let pred = c.predicate;
        let Some(cb) = body[br].typed::<llvm::CondBrOp>() else { continue };
        if cb.condition != body[cmp].results[0] {
            continue;
        }
        // the edge on along the bytes: to the latch on `ne`, the other on `eq`
        let on = match pred {
            llvm::ICmpPredicate::Ne => cb.true_dest,
            llvm::ICmpPredicate::Eq => cb.false_dest,
            _ => continue,
        };
        let (on_ops, out) = if on == cb.true_dest { (&cb.true_dest_operands, cb.false_dest) } else { (&cb.false_dest_operands, cb.true_dest) };
        if on != lb || !on_ops.is_empty() || out == hb || out == lb {
            continue;
        }
        // the latch: `p + 1`, back to the header with it
        let [step, back] = body.block_ops(lb)[..] else { continue };
        let Some(g) = body[step].typed::<llvm::GEPOp>() else { continue };
        let one = matches!(&g.raw_constant_indices, Attribute::DenseArray { values, .. } if values.len() == 1) && g.dynamic_indices.is_empty();
        let byte_step = matches!(&g.elem_type, Attribute::Type(Type::Integer { width: 8, .. }));
        let plus_one = matches!(&g.raw_constant_indices, Attribute::DenseArray { values, .. } if values.first().is_some_and(|v| &**v == "1"));
        if g.base != p || !one || !byte_step || !plus_one {
            continue;
        }
        let elem_type = g.elem_type.clone();
        let q = body[step].results[0];
        let Some(j) = body[back].typed::<llvm::BrOp>() else { continue };
        if j.dest != hb || j.dest_operands[..] != [q] || body[q].uses.len() != 1 {
            continue;
        }
        let Some(&pt) = body.block_ops(pb).last() else { continue };
        let Some(pj) = body[pt].typed::<llvm::BrOp>() else { continue };
        if pj.dest != hb {
            continue;
        }
        let start = pj.dest_operands[0];
        // `start + strlen(start)` before the preheader's jump, the jump passing it
        let i64t = Type::int(64);
        let call = body.create_op_for(pb, alloc::boxed::Box::new(crate::call_op("strlen", alloc::vec![start], alloc::vec![body[start].ty.clone()], alloc::vec![i64t.clone()])));
        let at = body.block_ops(pb).len() - 1;
        body.insert(call, pb, Some(at));
        let n = body[call].results[0];
        let gep = llvm::GEPOp {
            base: start,
            dynamic_indices: alloc::vec![n],
            raw_constant_indices: Attribute::dense_i32::<i32>(&[i32::MIN]),
            elem_type,
            base_ty: body[start].ty.clone(),
            dynamic_indices_ty: alloc::vec![i64t],
            res: body[start].ty.clone(),
            ..Default::default()
        };
        let end = body.create_op_for(pb, alloc::boxed::Box::new(gep));
        let at = body.block_ops(pb).len() - 1;
        body.insert(end, pb, Some(at));
        let e = body[end].results[0];
        body.set_operand(pt, 0, e);
    }
}

/// Loops tested at the bottom (LLVM's `LoopRotate`): a header that computes a condition and
/// branches on it, copied to the end of each latch in place of its jump back, so each round
/// ends in one compare-and-branch rather than a jump to the test. The header stays, run once,
/// as the guard before the first round. The values it made that are used past it reach its two
/// successors as new block arguments, from the header and from each latch's copy.
///
/// For a header of a few pure ops and loads whose two successors each have it as their only
/// predecessor, entered back by jumps.
pub fn rotate_loops(body: &mut Body<'_>, f: OpId) {
    let region = body[f].regions()[0];
    let mut done: BTreeSet<BlockId> = BTreeSet::new();
    loop {
        let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        let cfg = Cfg::of(body, &blocks);
        let idom = Licm::dominators(&cfg.succs, &cfg.preds);
        let dominates = |a: usize, mut b: usize| loop {
            if a == b {
                return true;
            }
            match idom[b] {
                Some(p) if p != b => b = p,
                _ => return false,
            }
        };
        let at: alloc::collections::BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let mut rotated = false;
        for &h in cfg.loops.keys() {
            let hb = blocks[h];
            if done.contains(&hb) || h == 0 {
                continue;
            }
            done.insert(hb);
            let latches: Vec<usize> = cfg.preds[h].iter().copied().filter(|&p| dominates(h, p)).collect();
            if latches.is_empty() || latches.iter().any(|&l| l == h || !body.block_ops(blocks[l]).last().is_some_and(|&t| body[t].is::<llvm::BrOp>())) {
                continue;
            }
            let ops = body.block_ops(hb);
            let Some((&t, inner)) = ops.split_last() else { continue };
            if inner.len() > 6 || !inner.iter().all(|&o| Licm::pure(body, o) || body[o].typed::<llvm::LoadOp>().is_some_and(|l| !l.volatile_ && plain(l.ordering))) {
                continue;
            }
            let Some(cb) = body[t].typed::<llvm::CondBrOp>() else { continue };
            let (s1, s2) = (cb.true_dest, cb.false_dest);
            let (Some(&i1), Some(&i2)) = (at.get(&s1), at.get(&s2)) else { continue };
            if s1 == s2 || s1 == hb || s2 == hb || cfg.preds[i1][..] != [h] || cfg.preds[i2][..] != [h] {
                continue;
            }
            // the header's values used past it, each use under one successor
            let mut live: Vec<ValueId> = body[hb].args.iter().copied().collect();
            live.extend(inner.iter().flat_map(|&o| body[o].results.iter().copied().collect::<Vec<_>>()));
            let mut moves: Vec<(ValueId, [Vec<crate::Use>; 2])> = Vec::new();
            let mut ok = true;
            for &v in &live {
                let mut under: [Vec<crate::Use>; 2] = [Vec::new(), Vec::new()];
                for u in body[v].uses.iter() {
                    let Some(ub) = body[u.op].parent else { continue };
                    if ub == hb {
                        continue;
                    }
                    let Some(&ui) = at.get(&ub) else {
                        ok = false;
                        break;
                    };
                    if dominates(i1, ui) {
                        under[0].push(*u);
                    } else if dominates(i2, ui) {
                        under[1].push(*u);
                    } else {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    break;
                }
                if under.iter().any(|u| !u.is_empty()) {
                    moves.push((v, under));
                }
            }
            if !ok {
                continue;
            }
            // the successors take the values as arguments
            let mut t_ops = cb.true_dest_operands.clone();
            let mut f_ops = cb.false_dest_operands.clone();
            let (cond, ann) = (cb.condition, cb.loop_annotation.clone());
            for (v, under) in moves {
                for (k, (s, uses)) in [(s1, &under[0]), (s2, &under[1])].into_iter().enumerate() {
                    if uses.is_empty() {
                        continue;
                    }
                    let ty = body[v].ty.clone();
                    let a = body.add_arg(s, ty);
                    for u in uses {
                        body.set_operand(u.op, u.index as usize, a);
                    }
                    if k == 0 { t_ops.push(v) } else { f_ops.push(v) }
                }
            }
            let new = branch(body, cond, (s1, t_ops), (s2, f_ops), ann);
            body.erase(t);
            let id = body.create_op_for(hb, new);
            body.insert(id, hb, None);
            // each latch: the header's ops and branch in place of its jump back
            for &l in &latches {
                let lb = blocks[l];
                let Some(&j) = body.block_ops(lb).last() else { continue };
                let Some(jump) = body[j].typed::<llvm::BrOp>() else { continue };
                let mut map = crate::Mapping::default();
                for (&a, &v) in body[hb].args.clone().iter().zip(jump.dest_operands.clone().iter()) {
                    map.map(a, v);
                }
                body.erase(j);
                for o in body.block_ops(hb) {
                    let c = body.clone_op(o, &mut map);
                    body.insert(c, lb, None);
                }
            }
            rotated = true;
            break;
        }
        if !rotated {
            break;
        }
    }
}

/// A branch to two short arms that meet again (or to one, the other edge going straight to
/// where it ends) as `select`s (`SimplifyCFG`'s `FoldTwoEntryPHINode` / speculation): the arms'
/// few pure ops run unconditionally in the branching block, which then jumps to the meeting
/// block with each argument the arms pass differently picked by the condition. No branch to
/// mispredict on a condition that comes out either way (a search tree's left or right).
fn if_convert(body: &mut Body<'_>, f: OpId) {
    let region = body[f].regions()[0];
    let mut changed = true;
    while changed {
        changed = false;
        let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        let mut preds: alloc::collections::BTreeMap<BlockId, usize> = alloc::collections::BTreeMap::new();
        for &b in &blocks {
            if let Some(&t) = body.block_ops(b).last() {
                for s in body[t].successors().iter() {
                    *preds.entry(*s).or_default() += 1;
                }
            }
        }
        // an arm: a block of `b` alone, without arguments, of a few pure ops and a jump
        let arm = |body: &Body<'_>, a: BlockId, b: BlockId| -> Option<(Vec<OpId>, BlockId, Vec<ValueId>)> {
            if a == b || preds.get(&a) != Some(&1) || !body[a].args.is_empty() {
                return None;
            }
            let ops = body.block_ops(a);
            let (&j, inner) = ops.split_last()?;
            let br = body[j].typed::<llvm::BrOp>()?;
            if inner.len() > 3 || !inner.iter().all(|&o| Licm::pure(body, o)) {
                return None;
            }
            Some((inner.to_vec(), br.dest, br.dest_operands.clone()))
        };
        for &b in &blocks {
            let Some(&t) = body.block_ops(b).last() else { continue };
            let Some(cb) = body[t].typed::<llvm::CondBrOp>() else { continue };
            let (c, td, fd) = (cb.condition, cb.true_dest, cb.false_dest);
            let (t_ops, f_ops) = (cb.true_dest_operands.clone(), cb.false_dest_operands.clone());
            if td == fd || td == b || fd == b {
                continue;
            }
            // each side: (ops run, the block they end at, what they pass it, the arm block)
            let side = |body: &Body<'_>, d: BlockId, ops: &[ValueId]| match arm(body, d, b) {
                Some((run, m, pass)) if ops.is_empty() => Some((run, m, pass, Some(d))),
                _ => Some((Vec::new(), d, ops.to_vec(), None)),
            };
            let (Some(x), Some(y)) = (side(body, td, &t_ops), side(body, fd, &f_ops)) else { continue };
            if x.1 != y.1 || (x.3.is_none() && y.3.is_none()) || x.1 == b || x.2.len() != y.2.len() {
                continue;
            }
            let m = x.1;
            let differ = x.2.iter().zip(&y.2).filter(|(p, q)| p != q).count();
            if differ == 0 || differ > 2 || x.0.len() + y.0.len() > 4 {
                continue;
            }
            body.erase(t);
            for &o in x.0.iter().chain(&y.0) {
                body.detach(o);
                body.insert(o, b, None);
            }
            let mut pass = Vec::new();
            for (&p, &q) in x.2.iter().zip(&y.2) {
                if p == q {
                    pass.push(p);
                    continue;
                }
                let res = body[p].ty.clone();
                let s = llvm::SelectOp { condition: c, true_value: p, false_value: q, condition_ty: body[c].ty.clone(), res, ..Default::default() };
                let id = body.create_op_for(b, alloc::boxed::Box::new(s));
                body.insert(id, b, None);
                pass.push(body[id].results[0]);
            }
            let j = jump(body, m, pass, None);
            let id = body.create_op_for(b, j);
            body.insert(id, b, None);
            for a in [x.3, y.3].into_iter().flatten() {
                for o in body.block_ops(a).into_iter().rev() {
                    body.erase(o);
                }
                let kept: Vec<BlockId> = body[region].blocks.iter().copied().filter(|&k| k != a).collect();
                body[region].blocks = kept.into();
            }
            changed = true;
            break;
        }
    }
}

/// A block whose one predecessor ends in a jump to it alone, made part of that predecessor
/// (`SimplifyCFG`'s `MergeBlockIntoPredecessor`): its arguments the values passed, its ops at
/// the predecessor's end in place of the jump. Straight-line code in one block, for what works
/// within a block (pairing loads, folding into addressing modes).
pub fn merge_blocks(body: &mut Body<'_>, f: OpId) {
    let region = body[f].regions()[0];
    loop {
        let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        let mut preds: alloc::collections::BTreeMap<BlockId, usize> = alloc::collections::BTreeMap::new();
        for &b in &blocks {
            if let Some(&t) = body.block_ops(b).last() {
                for s in body[t].successors().iter() {
                    *preds.entry(*s).or_default() += 1;
                }
            }
        }
        let mut merged = false;
        for &b in &blocks {
            let Some(&j) = body.block_ops(b).last() else { continue };
            let Some(br) = body[j].typed::<llvm::BrOp>() else { continue };
            let s = br.dest;
            if s == b || s == blocks[0] || preds.get(&s) != Some(&1) || br.loop_annotation.is_some() {
                continue;
            }
            let passed = br.dest_operands.clone();
            let args: Vec<ValueId> = body[s].args.iter().copied().collect();
            body.erase(j);
            for (a, v) in args.into_iter().zip(passed) {
                body.replace_all_uses(a, v);
            }
            for o in body.block_ops(s) {
                body.detach(o);
                body.insert(o, b, None);
            }
            let kept: Vec<BlockId> = body[region].blocks.iter().copied().filter(|&k| k != s).collect();
            body[region].blocks = kept.into();
            merged = true;
            break;
        }
        if !merged {
            break;
        }
    }
}
