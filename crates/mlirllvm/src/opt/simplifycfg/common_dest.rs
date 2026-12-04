//! LLVM's `foldBranchToCommonDest`: a block that is a comparison and a branch (and at most one
//! cheap instruction more), one of whose ways a predecessor's branch also goes, folded into
//! that predecessor: its condition and the block's, the latter computed there, joined by an
//! `and` / `or` (`or.cond`; a `select` where the second could be poison when the first is not).
//!
//! As with LLVM's default options and no branch weights; a predecessor is taken in block order.

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use super::super::earlycse::finverse;
use super::super::poison::implies_poison;
use super::{Preds, phis, safe_to_speculate, speculation_cost};
use crate::ir::{BinOp, BlockId, Constant, Flags, Function, Inst, InstId, Op, Type, Value};

/// LLVM's `BonusInstThreshold` (`SimplifyCFGOptions`).
const BONUS_INSTS: usize = 1;

/// The value `phi` takes from `b`.
fn incoming(f: &Function, phi: InstId, b: BlockId) -> Option<Value> {
    let Op::Phi { blocks, .. } = &f.inst(phi).op else {
        return None;
    };
    blocks
        .iter()
        .position(|&x| x == b)
        .map(|k| f.inst(phi).args[k].clone())
}

/// LLVM's `safeToMergeTerminators`: the successors both have take the same values from both.
fn mergeable(f: &Function, b: BlockId, p: BlockId) -> bool {
    let bs = f.successors(b);
    f.successors(p)
        .into_iter()
        .filter(|s| bs.contains(s))
        .all(|s| {
            phis(f, s)
                .into_iter()
                .all(|pn| incoming(f, pn, b) == incoming(f, pn, p))
        })
}

fn uses(f: &Function, i: InstId) -> Vec<(BlockId, InstId)> {
    f.walk()
        .filter(|&(_, u)| f.inst(u).args.contains(&Value::Inst(i)))
        .collect()
}

pub(super) fn fold_branch_to_common_dest(f: &mut Function, b: BlockId, cache: &mut Preds) -> bool {
    let Some(bi) = f.terminator(b) else {
        return false;
    };
    let Op::CondBr(s0, s1) = f.inst(bi).op else {
        return false;
    };
    let Value::Inst(cond) = f.inst(bi).args[0] else {
        return false;
    };
    let ok_cond = matches!(
        f.inst(cond).op,
        Op::ICmp(..)
            | Op::FCmp(..)
            | Op::Bin(..)
            | Op::Select(_)
            | Op::Cast(crate::ir::CastOp::Trunc, _)
    );
    if !ok_cond || !f.block(b).insts.contains(&cond) || s0 == b || s1 == b || !phis(f, b).is_empty()
    {
        return false;
    }
    // the predecessors, each with the common successor, the operation, whether its condition
    // is inverted (LLVM's `shouldFoldCondBranchesToCommonDestination`)
    let mut preds: Vec<(BlockId, bool, bool)> = Vec::new();
    let mut seen: Vec<BlockId> = Vec::new();
    for p in cache.of(f, b) {
        if seen.contains(&p) {
            continue;
        }
        seen.push(p);
        let Some(pt) = f.terminator(p) else { continue };
        let Op::CondBr(p0, p1) = f.inst(pt).op else {
            continue;
        };
        if !mergeable(f, b, p) {
            continue;
        }
        let recipe = if p0 == s0 {
            Some((true, false))
        } else if p1 == s1 {
            Some((false, false))
        } else if p0 == s1 {
            Some((false, true))
        } else if p1 == s0 {
            Some((true, true))
        } else {
            None
        };
        if let Some((or, invert)) = recipe {
            preds.push((p, or, invert));
        }
    }
    if preds.is_empty() {
        return false;
    }
    // the other instructions: safe to run there, cheap, used only here (the function scanned for
    // uses last: the cheap checks first)
    let body: Vec<InstId> = f.block(b).insts[..f.block(b).insts.len() - 1].to_vec();
    let mut bonus = 0;
    for &i in &body {
        if i == cond {
            continue;
        }
        if !safe_to_speculate(f.inst(i)) {
            return false;
        }
        if speculation_cost(f.inst(i)) != 0 {
            bonus += preds.len();
            if bonus > BONUS_INSTS {
                return false;
            }
        }
    }
    // every use of the block's instructions, in one walk
    let mut used: Vec<(InstId, InstId)> = Vec::new();
    for (_, u) in f.walk() {
        for a in &f.inst(u).args {
            if let Value::Inst(d) = a
                && body.contains(d)
            {
                used.push((*d, u));
            }
        }
    }
    if used.iter().filter(|(d, _)| *d == cond).count() != 1 {
        return false;
    }
    for (k, &i) in body.iter().enumerate() {
        if i == cond {
            continue;
        }
        let later = &body[k + 1..];
        let local = used
            .iter()
            .filter(|(d, _)| *d == i)
            .all(|&(_, u)| match &f.inst(u).op {
                // once, from here
                Op::Phi { .. } => {
                    incoming(f, u, b) == Some(Value::Inst(i))
                        && used.iter().filter(|&&x| x == (i, u)).count() == 1
                }
                _ => later.contains(&u) || u == bi,
            });
        if !local {
            return false;
        }
    }
    let (p, or, invert) = preds[0];
    perform(f, b, p, or, invert, &body);
    cache.clear();
    true
}

/// LLVM's `performBranchToCommonDestFolding`.
fn perform(f: &mut Function, b: BlockId, p: BlockId, or: bool, invert: bool, body: &[InstId]) {
    let mut names = f.names();
    let pt = f.terminator(p).expect("a branch");
    let bi = f.terminator(b).expect("a branch");
    let before = |f: &mut Function, inst: Inst| {
        let n = f.new_inst(inst);
        let at = f.block(p).insts.len() - 1;
        f.block_mut(p).insts.insert(at, n);
        n
    };
    if invert {
        // LLVM's `InvertBranch`
        let c = f.inst(pt).args[0].clone();
        let one_use_cmp = matches!(&c, Value::Inst(ci) if matches!(f.inst(*ci).op, Op::ICmp(..) | Op::FCmp(..)) && uses(f, *ci).len() == 1);
        if let (true, Value::Inst(ci)) = (one_use_cmp, &c) {
            match &mut f.inst_mut(*ci).op {
                Op::ICmp(pr, _) => *pr = pr.inverse(),
                Op::FCmp(pr, _) => *pr = finverse(*pr),
                _ => {}
            }
        } else {
            let name = match &c {
                Value::Inst(ci) => f.inst(*ci).name.clone(),
                Value::Arg(k) => f.params.get(*k as usize).and_then(|a| a.name.clone()),
                Value::Const(_) => None,
            }
            .map(|n| f.unique_name(&format!("{n}.not"), &mut names));
            let not = before(
                f,
                Inst {
                    op: Op::Bin(BinOp::Xor, Flags::default()),
                    ty: Type::I1,
                    args: vec![c, Value::Const(Constant::int(1, 1))],
                    name,
                },
            );
            f.inst_mut(pt).args[0] = Value::Inst(not);
        }
        if let Op::CondBr(x, y) = &mut f.inst_mut(pt).op {
            core::mem::swap(x, y);
        }
    }
    let Op::CondBr(p0, _) = f.inst(pt).op else {
        unreachable!()
    };
    let Op::CondBr(s0, s1) = f.inst(bi).op else {
        unreachable!()
    };
    let unique = if p0 == b { s0 } else { s1 };
    // addPredecessorToBlock
    for pn in phis(f, unique) {
        let v = incoming(f, pn, b).expect("an incoming value");
        f.inst_mut(pn).args.push(v);
        if let Op::Phi { blocks, .. } = &mut f.inst_mut(pn).op {
            blocks.push(p);
        }
    }
    if let Op::CondBr(x, y) = &mut f.inst_mut(pt).op {
        if *x == b {
            *x = unique;
        } else {
            *y = unique;
        }
    }
    // cloneInstructionsIntoPredecessorBlockAndUpdateSSAUses
    let mut map: Vec<(InstId, InstId)> = Vec::new();
    for &i in body {
        let mut inst = f.inst(i).clone();
        for a in &mut inst.args {
            if let Value::Inst(d) = a
                && let Some(&(_, n)) = map.iter().find(|(o, _)| o == d)
            {
                *a = Value::Inst(n);
            }
        }
        let n = before(f, inst);
        // the clone takes the name; the old one is `<name>.old`
        let old = f.inst(i).name.clone().unwrap_or_default();
        f.inst_mut(i).name = Some(f.unique_name(&format!("{old}.old"), &mut names));
        map.push((i, n));
        // the phis' values from `p` (just added) are the clone
        for (_, u) in uses(f, i) {
            if let Op::Phi { blocks, .. } = f.inst(u).op.clone() {
                for (k, &from) in blocks.iter().enumerate() {
                    if from == p && f.inst(u).args[k] == Value::Inst(i) {
                        f.inst_mut(u).args[k] = Value::Inst(n);
                    }
                }
            }
        }
    }
    let bc = map
        .iter()
        .find(|(o, _)| Value::Inst(*o) == f.inst(bi).args[0])
        .map(|&(_, n)| Value::Inst(n))
        .expect("the condition cloned");
    let pc = f.inst(pt).args[0].clone();
    let name = Some(f.unique_name("or.cond", &mut names));
    let inst = if implies_poison(f, &bc, &pc) {
        Inst {
            op: Op::Bin(if or { BinOp::Or } else { BinOp::And }, Flags::default()),
            ty: Type::I1,
            args: vec![pc, bc],
            name,
        }
    } else {
        let (t, e) = if or {
            (Value::Const(Constant::int(1, 1)), bc)
        } else {
            (bc, Value::Const(Constant::int(1, 0)))
        };
        Inst {
            op: Op::Select(Default::default()),
            ty: Type::I1,
            args: vec![pc, t, e],
            name,
        }
    };
    let c = before(f, inst);
    f.inst_mut(pt).args[0] = Value::Inst(c);
}
