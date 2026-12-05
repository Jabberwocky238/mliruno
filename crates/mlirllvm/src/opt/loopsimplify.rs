//! LLVM's `LoopSimplify` (as the loop pass manager runs it before `licm`, not keeping LCSSA),
//! the part of it there is: each loop, inner ones first, given a preheader (`.preheader`, a
//! block the edges from outside go through, placed after one of them) and exits only it
//! leads to (`.loopexit`); a loop of several back edges split into an outer loop and an inner
//! one where a header `phi` tells them apart (`separateNestedLoop`, `.outer`), else given one
//! latch (`insertUniqueBackedgeBlock`, `.backedge`); then the header's `phi`s simplified.
//!
//! Not (yet): exiting blocks folded together, dead predecessors cut, branches on `undef`
//! resolved.

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use super::dom::DomTree;
use super::loops::Loops;
use super::simplify::{Query, simplify};
use crate::ir::{BlockId, Function, Inst, Op, Type, Value};

/// LLVM's `simplifyLoop` of every loop, top-level loops last first, each nest inner loops
/// first. Whether it changed something; the dominator tree and loops of what it leaves.
pub(super) fn run(f: &mut Function) -> (bool, DomTree, Loops) {
    let dt = DomTree::of(f);
    let loops = Loops::of(f, &dt);
    if loops.all.is_empty() {
        return (false, dt, loops);
    }
    // LoopInfo's order: top-level loops by their headers in post-order, sub-loops in order;
    // each nest breadth first, then taken from the back
    let pos = |b: BlockId| dt.rpo().iter().position(|&x| x == b);
    let children = |p: Option<usize>| {
        let mut c: Vec<usize> = (0..loops.all.len())
            .filter(|&k| loops.all[k].parent == p)
            .collect();
        c.sort_by_key(|&k| pos(loops.all[k].header));
        c
    };
    let mut order: Vec<BlockId> = Vec::new();
    for top in children(None).into_iter().rev() {
        let mut nest = vec![top];
        let mut at = 0;
        while at < nest.len() {
            nest.extend(children(Some(nest[at])));
            at += 1;
        }
        order.extend(nest.iter().rev().map(|&k| loops.all[k].header));
    }
    let mut changed = false;
    let mut cached = Some((dt, loops));
    // a stack: what separateNestedLoop splits out is looked at next
    order.reverse();
    while let Some(h) = order.pop() {
        let (dt, loops) = cached.take().unwrap_or_else(|| analyses(f));
        let mut outers = Vec::new();
        if simplify_one(f, h, &dt, &loops, &mut outers) {
            changed = true;
        } else {
            cached = Some((dt, loops));
        }
        order.extend(outers);
    }
    let (dt, loops) = cached.unwrap_or_else(|| analyses(f));
    (changed, dt, loops)
}

/// LLVM's `predecessors`: a block's predecessors, newest use first (the reverse of the order
/// the function has them in).
fn preds(dt: &DomTree, b: BlockId) -> Vec<BlockId> {
    let mut out: Vec<BlockId> = Vec::new();
    for &p in dt.preds(b).iter().rev() {
        out.push(p);
    }
    out
}

/// LLVM's `simplifyOneLoop` of the loop headed by `h`; the headers of the loops it splits out
/// around it (`separateNestedLoop`) go to `outers`.
fn simplify_one(
    f: &mut Function,
    h: BlockId,
    dt: &DomTree,
    loops: &Loops,
    outers: &mut Vec<BlockId>,
) -> bool {
    let mut changed = false;
    let mut first = true;
    // ReprocessLoop
    loop {
        let mut fresh;
        let (mut dt, mut loops) = if first {
            (dt, loops)
        } else {
            fresh = analyses(f);
            (&fresh.0, &fresh.1)
        };
        first = false;
        let Some(mut k) = loops.loop_of(h).filter(|&k| loops.all[k].header == h) else {
            return changed;
        };
        let mut local = false;
        if loops.preheader(f, dt, k).is_none() {
            let l = &loops.all[k];
            let outside: Vec<BlockId> = unique(
                preds(dt, h)
                    .into_iter()
                    .filter(|&p| !l.contains(p) && dt.is_reachable(p)),
            );
            // (no edge of an indirectbr split: the loop is left without one)
            if !outside.is_empty() && !outside.iter().any(|&p| indirect(f, p)) && !pad(f, h) {
                let blocks = l.blocks.clone();
                let pre = split_predecessors(f, h, &outside, ".preheader");
                place_carefully(f, pre, &outside, &blocks);
                local = true;
            }
        }
        if local {
            fresh = analyses(f);
            (dt, loops) = (&fresh.0, &fresh.1);
            k = loops.loop_of(h).expect("still a loop");
        }
        // formDedicatedExitBlocks: each exit once, in the loop's block order
        let l = &loops.all[k];
        let mut seen: Vec<BlockId> = Vec::new();
        let mut rewrite: Vec<(BlockId, Vec<BlockId>)> = Vec::new();
        for &b in &l.blocks {
            for s in f.successors(b) {
                if l.contains(s) || seen.contains(&s) {
                    continue;
                }
                seen.push(s);
                let ps = unique(preds(dt, s).into_iter());
                let inside: Vec<BlockId> = ps.iter().copied().filter(|&p| l.contains(p)).collect();
                if inside.len() != ps.len() && !inside.iter().any(|&p| indirect(f, p)) && !pad(f, s) {
                    rewrite.push((s, inside));
                }
            }
        }
        if !rewrite.is_empty() {
            for (s, inside) in rewrite {
                split_predecessors(f, s, &inside, ".loopexit");
            }
            local = true;
            fresh = analyses(f);
            (dt, loops) = (&fresh.0, &fresh.1);
            k = loops.loop_of(h).expect("still a loop");
        }
        changed |= local;
        // several back edges: a nested loop split out, else one block they all go through
        let l = &loops.all[k];
        if l.latches.len() > 1
            && let Some(pre) = loops.preheader(f, dt, k)
        {
            let backedges: Vec<BlockId> = preds(dt, h).into_iter().filter(|&p| p != pre).collect();
            if backedges.len() < 8 && !convergent(f, &l.blocks) {
                // (it may simplify phis: something changes below anyway)
                if let Some(outer) = partition(f, h, l) {
                    let blocks = l.blocks.clone();
                    let nb = split_predecessors(f, h, &outer, ".outer");
                    place_carefully(f, nb, &outer, &blocks);
                    outers.push(nb);
                    changed = true;
                    continue;
                }
            }
            // (no edge of an indirectbr split)
            if !preds(dt, h).into_iter().any(|p| indirect(f, p)) {
                unique_backedge(f, h, pre, &backedges);
                changed = true;
            }
        }
        changed |= simplify_header_phis(f, h);
        return changed;
    }
}

/// Whether block `b` begins an exception handler: its predecessors not split (LLVM's
/// `canSplitPredecessors`; a landingpad's way of it, `.split-lp`, is not here).
fn pad(f: &Function, b: BlockId) -> bool {
    f.block(b).insts.iter().find(|&&i| !f.is_phi(i)).is_some_and(|&i| f.inst(i).op.is_eh_pad())
}

/// Whether block `b` ends in an `indirectbr` (whose edges cannot be split).
fn indirect(f: &Function, b: BlockId) -> bool {
    f.terminator(b).is_some_and(|t| matches!(f.inst(t).op, Op::IndirectBr(_)))
}

/// Whether a block of the loop calls something `convergent`.
fn convergent(f: &Function, blocks: &[BlockId]) -> bool {
    blocks.iter().any(|&b| {
        f.block(b).insts.iter().any(|&i| match &f.inst(i).op {
            Op::Call(c) | Op::Invoke { call: c, .. } => {
                c.attrs.func.iter().any(|a| a == "convergent")
            }
            _ => false,
        })
    })
}

/// What a `phi` simplifies to, if it does without dominance (all its values but itself the
/// same), else asking [`simplify`].
fn simple_phi(f: &Function, phi: crate::ir::InstId) -> Option<Value> {
    let undef = |a: &Value| {
        a.as_const()
            .is_some_and(|c| super::fold::is_undef(c) || super::fold::is_poison(c))
    };
    if f.inst(phi).args.iter().any(undef) {
        let dt = DomTree::of(f);
        return simplify(
            &Query {
                f,
                dt: &dt,
                at: phi,
            },
            phi,
        );
    }
    let me = Value::Inst(phi);
    let mut vals = f.inst(phi).args.iter().filter(|a| **a != me);
    let first = vals.next().cloned();
    first.filter(|v| vals.all(|a| a == v))
}

/// The header's `phi`s that simplify replaced. Whether there was one.
fn simplify_header_phis(f: &mut Function, h: BlockId) -> bool {
    let mut changed = false;
    for phi in header_phis(f, h) {
        if let Some(v) = simple_phi(f, phi) {
            f.replace_all_uses(&Value::Inst(phi), &v);
            f.remove(h, phi);
            changed = true;
        }
    }
    changed
}

fn header_phis(f: &Function, h: BlockId) -> Vec<crate::ir::InstId> {
    f.block(h)
        .insts
        .iter()
        .copied()
        .take_while(|&i| f.is_phi(i))
        .collect()
}

/// LLVM's `findPHIToPartitionLoops`: the header's `phi`s simplified until one takes itself
/// from inside the loop; the blocks it takes something else from (the outer loop's
/// predecessors).
fn partition(f: &mut Function, h: BlockId, l: &super::loops::Loop) -> Option<Vec<BlockId>> {
    for phi in header_phis(f, h) {
        if let Some(v) = simple_phi(f, phi) {
            f.replace_all_uses(&Value::Inst(phi), &v);
            f.remove(h, phi);
            continue;
        }
        let inst = f.inst(phi);
        let Op::Phi { blocks, .. } = &inst.op else {
            unreachable!()
        };
        let me = Value::Inst(phi);
        // an edge of an indirectbr cannot be split
        if (0..blocks.len()).any(|n| (inst.args[n] != me || !l.contains(blocks[n])) && indirect(f, blocks[n])) {
            return None;
        }
        if (0..blocks.len()).any(|n| inst.args[n] == me && l.contains(blocks[n])) {
            let outer = (0..blocks.len())
                .filter(|&n| inst.args[n] != me || !l.contains(blocks[n]))
                .map(|n| blocks[n])
                .collect();
            return Some(outer);
        }
    }
    None
}

/// LLVM's `insertUniqueBackedgeBlock`: a block `<header>.backedge` after the last of
/// `backedges` that they jump to instead of the header, which it jumps to; each header `phi`
/// takes the preheader's value and, from it, a `phi` of the back edges' (`<name>.be`), or
/// their one value.
fn unique_backedge(f: &mut Function, h: BlockId, pre: BlockId, backedges: &[BlockId]) -> BlockId {
    let mut names = f.names();
    let base = format!("{}.backedge", f.block(h).name.as_deref().unwrap_or(""));
    let name = f.unique_name(&base, &mut names);
    let nb = f.new_block(Some(name));
    let last = *backedges.last().expect("a back edge");
    let at = f
        .layout
        .iter()
        .position(|&x| x == last)
        .expect("in the layout");
    f.layout.insert(at + 1, nb);
    let br = f.new_inst(Inst {
        op: Op::Br(h),
        ty: Type::Void,
        args: Vec::new(),
        name: None,
    });
    f.block_mut(nb).insts.push(br);
    for phi in header_phis(f, h) {
        let inst = f.inst(phi).clone();
        let Op::Phi { blocks, fmf } = &inst.op else {
            unreachable!()
        };
        let base = format!("{}.be", inst.name.as_deref().unwrap_or(""));
        let name = f.unique_name(&base, &mut names);
        let (mut bb, mut ba): (Vec<BlockId>, Vec<Value>) = (Vec::new(), Vec::new());
        let mut pre_val = None;
        for n in 0..blocks.len() {
            if blocks[n] == pre {
                pre_val = Some(inst.args[n].clone());
            } else {
                bb.push(blocks[n]);
                ba.push(inst.args[n].clone());
            }
        }
        let v = if ba.iter().all(|a| *a == ba[0]) {
            names.remove(&name);
            ba[0].clone()
        } else {
            let np = f.new_inst(Inst {
                op: Op::Phi {
                    blocks: bb,
                    fmf: *fmf,
                },
                ty: inst.ty.clone(),
                args: ba,
                name: Some(name),
            });
            let t = f.block(nb).insts.len() - 1;
            f.block_mut(nb).insts.insert(t, np);
            Value::Inst(np)
        };
        let p = f.inst_mut(phi);
        if let Op::Phi { blocks, .. } = &mut p.op {
            *blocks = vec![pre, nb];
        }
        p.args = vec![pre_val.expect("a preheader value"), v];
    }
    for &b in backedges {
        let t = f.terminator(b).expect("a terminator");
        for s in f.inst_mut(t).op.successors_mut() {
            if *s == h {
                *s = nb;
            }
        }
    }
    nb
}

fn analyses(f: &Function) -> (DomTree, Loops) {
    let dt = DomTree::of(f);
    let loops = Loops::of(f, &dt);
    (dt, loops)
}

/// Each block once, in order.
fn unique(it: impl Iterator<Item = BlockId>) -> Vec<BlockId> {
    let mut out: Vec<BlockId> = Vec::new();
    for b in it {
        if !out.contains(&b) {
            out.push(b);
        }
    }
    out
}

/// LLVM's `SplitBlockPredecessors`: a block `<name of b><suffix>` before `b` jumping to it, the
/// edges from `ps` to `b` going through it; `b`'s `phi`s take what came from `ps` from it, a
/// `phi` of its own (`<name>.ph`) when that differs between them (`UpdatePHINodes`).
fn split_predecessors(f: &mut Function, b: BlockId, ps: &[BlockId], suffix: &str) -> BlockId {
    let mut names = f.names();
    let base = format!("{}{suffix}", f.block(b).name.as_deref().unwrap_or(""));
    let name = f.unique_name(&base, &mut names);
    let nb = f.new_block(Some(name));
    let at = f
        .layout
        .iter()
        .position(|&x| x == b)
        .expect("in the layout");
    f.layout.insert(at, nb);
    let br = f.new_inst(Inst {
        op: Op::Br(b),
        ty: Type::Void,
        args: Vec::new(),
        name: None,
    });
    f.block_mut(nb).insts.push(br);
    for &p in ps {
        let t = f.terminator(p).expect("a terminator");
        for s in f.inst_mut(t).op.successors_mut() {
            if *s == b {
                *s = nb;
            }
        }
    }
    let phis: Vec<_> = f
        .block(b)
        .insts
        .iter()
        .copied()
        .take_while(|&i| f.is_phi(i))
        .collect();
    for phi in phis {
        let inst = f.inst(phi).clone();
        let Op::Phi { blocks, fmf } = &inst.op else {
            unreachable!()
        };
        let from: Vec<usize> = (0..blocks.len())
            .filter(|&n| ps.contains(&blocks[n]))
            .collect();
        let first = blocks
            .iter()
            .position(|&x| x == ps[0])
            .map(|n| inst.args[n].clone());
        let same = first.filter(|v| from.iter().all(|&n| inst.args[n] == *v));
        let (mut kb, mut ka): (Vec<BlockId>, Vec<Value>) = (Vec::new(), Vec::new());
        for n in 0..blocks.len() {
            if !from.contains(&n) {
                kb.push(blocks[n]);
                ka.push(inst.args[n].clone());
            }
        }
        let v = match same {
            Some(v) => v,
            None => {
                // the new phi takes the values backwards, as LLVM removes them
                let base = format!("{}.ph", inst.name.as_deref().unwrap_or(""));
                let name = Some(f.unique_name(&base, &mut names));
                let (nbs, nas): (Vec<BlockId>, Vec<Value>) = from
                    .iter()
                    .rev()
                    .map(|&n| (blocks[n], inst.args[n].clone()))
                    .unzip();
                let np = f.new_inst(Inst {
                    op: Op::Phi {
                        blocks: nbs,
                        fmf: *fmf,
                    },
                    ty: inst.ty.clone(),
                    args: nas,
                    name,
                });
                f.block_mut(nb).insts.insert(0, np);
                Value::Inst(np)
            }
        };
        kb.push(nb);
        ka.push(v);
        let p = f.inst_mut(phi);
        if let Op::Phi { blocks, .. } = &mut p.op {
            *blocks = kb;
        }
        p.args = ka;
    }
    nb
}

/// LLVM's `placeSplitBlockCarefully`: the preheader `nb` left where it is if it follows one of
/// `ps`, else moved after the first of `ps` a block of the loop follows, else after the first.
fn place_carefully(f: &mut Function, nb: BlockId, ps: &[BlockId], blocks: &[BlockId]) {
    let at = f
        .layout
        .iter()
        .position(|&x| x == nb)
        .expect("in the layout");
    if at > 0 && ps.contains(&f.layout[at - 1]) {
        return;
    }
    let found = ps
        .iter()
        .copied()
        .find(|&p| {
            let i = f
                .layout
                .iter()
                .position(|&x| x == p)
                .expect("in the layout");
            f.layout.get(i + 1).is_some_and(|n| blocks.contains(n))
        })
        .unwrap_or(ps[0]);
    f.layout.remove(at);
    let i = f
        .layout
        .iter()
        .position(|&x| x == found)
        .expect("in the layout");
    f.layout.insert(i + 1, nb);
}
