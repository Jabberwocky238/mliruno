//! LLVM's `LoopSimplify` (as the loop pass manager runs it before `licm`, not keeping LCSSA),
//! the part of it there is: each loop, inner ones first, given a preheader (`.preheader`, a
//! block the edges from outside go through, placed after one of them) and exits only it
//! leads to (`.loopexit`); then the header's `phi`s simplified.
//!
//! Not (yet): a loop of several back edges split into nested loops (`separateNestedLoop`) or
//! given one latch (`insertUniqueBackedgeBlock`), exiting blocks folded together, dead
//! predecessors cut, branches on `undef` resolved.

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
    for h in order {
        let (dt, loops) = cached.take().unwrap_or_else(|| analyses(f));
        if simplify_one(f, h, &dt, &loops) {
            changed = true;
        } else {
            cached = Some((dt, loops));
        }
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

/// LLVM's `simplifyOneLoop` of the loop headed by `h`.
fn simplify_one(f: &mut Function, h: BlockId, dt: &DomTree, loops: &Loops) -> bool {
    let mut changed = false;
    let Some(k) = loops.loop_of(h).filter(|&k| loops.all[k].header == h) else {
        return false;
    };
    if loops.preheader(f, dt, k).is_none() {
        let l = &loops.all[k];
        let outside: Vec<BlockId> = unique(
            preds(dt, h)
                .into_iter()
                .filter(|&p| !l.contains(p) && dt.is_reachable(p)),
        );
        if !outside.is_empty() {
            let blocks = l.blocks.clone();
            let pre = split_predecessors(f, h, &outside, ".preheader");
            place_carefully(f, pre, &outside, &blocks);
            changed = true;
        }
    }
    // formDedicatedExitBlocks: each exit once, in the loop's block order
    let fresh;
    let (dt, loops) = if changed {
        fresh = analyses(f);
        (&fresh.0, &fresh.1)
    } else {
        (dt, loops)
    };
    let k = if changed {
        loops.loop_of(h).expect("still a loop")
    } else {
        k
    };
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
            if inside.len() != ps.len() {
                rewrite.push((s, inside));
            }
        }
    }
    for (s, inside) in rewrite {
        split_predecessors(f, s, &inside, ".loopexit");
        changed = true;
    }
    // the header's phis, now of the preheader and the latches (dominance only asked of one
    // with an undef value)
    let phis: Vec<_> = f
        .block(h)
        .insts
        .iter()
        .copied()
        .take_while(|&i| f.is_phi(i))
        .collect();
    let undef = |a: &Value| {
        a.as_const()
            .is_some_and(|c| super::fold::is_undef(c) || super::fold::is_poison(c))
    };
    let mut fresh_dt = None;
    for phi in phis {
        let simple = if f.inst(phi).args.iter().any(undef) {
            let dt = fresh_dt.get_or_insert_with(|| DomTree::of(f));
            simplify(&Query { f, dt, at: phi }, phi)
        } else {
            let me = Value::Inst(phi);
            let mut vals = f.inst(phi).args.iter().filter(|a| **a != me);
            let first = vals.next().cloned();
            first.filter(|v| vals.all(|a| a == v))
        };
        if let Some(v) = simple {
            f.replace_all_uses(&Value::Inst(phi), &v);
            f.remove(h, phi);
            changed = true;
        }
    }
    changed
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
