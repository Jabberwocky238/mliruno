//! Whether a call may write an `alloca` (BasicAA's `getModRefInfo` of a call and a location,
//! with GVN's `EarliestEscapeAnalysis`): not a `tail` call (it cannot see the caller's frame);
//! not one before which the `alloca` has escaped, unless an argument of it may point there and
//! the callee may write through it.
//!
//! What captures an address (LLVM's `DetermineUseCaptureKind`, the provenance): storing it,
//! `ptrtoint`, passing it to a call but where the parameter is `nocapture` / `captures(none)`
//! (or the intrinsic's is), anything else not a load or store through it, a comparison, a
//! return, or a pointer derived from it (`getelementptr`, casts, `select`, `phi`), whose uses
//! count as its.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use super::super::dom::DomTree;
use super::super::uses::Uses;
use crate::ir::{
    Attr, BlockId, CastOp, ConstKind, Constant, Function, InstId, Module, Op, Tail, Value,
};

/// The intrinsics whose pointer arguments are not captured, with the arguments they only read.
const INTRINSICS: &[(&str, &[usize])] = &[
    ("llvm.memcpy.", &[1]),
    ("llvm.memcpy.inline.", &[1]),
    ("llvm.memmove.", &[1]),
    ("llvm.memset.", &[]),
    ("llvm.memset.inline.", &[]),
    ("llvm.lifetime.", &[]),
    ("llvm.va_start", &[]),
    ("llvm.va_end", &[]),
    ("llvm.va_copy", &[1]),
    ("llvm.prefetch", &[0]),
    ("llvm.invariant.start", &[]),
    ("llvm.invariant.end", &[]),
];

/// LLVM's `DefaultMaxBBsToExplore` of `isPotentiallyReachable`.
const MAX_BLOCKS: usize = 32;

pub(super) struct Captures<'a> {
    pub(super) module: &'a Module,
    pub(super) dt: &'a DomTree,
}

/// The callee's name, of a direct call.
fn callee(f: &Function, c: InstId) -> Option<&str> {
    match f.inst(c).args.first() {
        Some(Value::Const(Constant {
            kind: ConstKind::Global(n),
            ..
        })) => Some(n),
        _ => None,
    }
}

fn intrinsic(name: &str) -> Option<&'static [usize]> {
    INTRINSICS
        .iter()
        .find(|(p, _)| name.starts_with(p))
        .map(|(_, r)| *r)
}

impl Captures<'_> {
    /// Whether argument `k` of call `c` has the attribute of `keyword` that `ok` takes, on the
    /// call or the callee's declaration.
    fn param(&self, f: &Function, c: InstId, k: usize, ok: impl Fn(&Attr) -> bool) -> bool {
        let Op::Call(call) = &f.inst(c).op else {
            return false;
        };
        if call.attrs.args.get(k).is_some_and(|a| a.0.iter().any(&ok)) {
            return true;
        }
        callee(f, c)
            .and_then(|n| self.module.functions.iter().find(|g| g.name == n))
            .is_some_and(|g| g.params.get(k).is_some_and(|p| p.attrs.0.iter().any(&ok)))
    }

    /// Whether passing argument `k` to call `c` captures it.
    fn captured_by_call(&self, f: &Function, c: InstId, k: usize) -> bool {
        if callee(f, c).and_then(intrinsic).is_some() {
            return false;
        }
        let none = |a: &Attr| match a {
            Attr::Other(w) => {
                w == "nocapture"
                    || (w.starts_with("captures(")
                        && !w.contains("provenance")
                        && !w.contains("all")
                        && !w.contains("ret"))
            }
            _ => false,
        };
        !self.param(f, c, k, none)
    }

    /// Whether call `c` only reads through argument `k`.
    fn reads_only(&self, f: &Function, c: InstId, k: usize) -> bool {
        if let Some(r) = callee(f, c).and_then(intrinsic) {
            return r.contains(&k);
        }
        self.param(
            f,
            c,
            k,
            |a| matches!(a, Attr::Other(w) if w == "readonly" || w == "readnone"),
        )
    }

    /// The instructions capturing `object`.
    fn capturing(&self, f: &Function, uses: &Uses, object: InstId) -> Vec<InstId> {
        let mut out = Vec::new();
        let mut seen: BTreeSet<InstId> = BTreeSet::new();
        let mut work = alloc::vec![object];
        seen.insert(object);
        while let Some(v) = work.pop() {
            let me = Value::Inst(v);
            for u in uses.users(v) {
                let inst = f.inst(u);
                let captures = match &inst.op {
                    Op::Load { .. } | Op::ICmp(..) | Op::Ret => false,
                    Op::Store { .. } => inst.args[0] == me,
                    Op::Gep { .. }
                    | Op::Cast(CastOp::BitCast | CastOp::AddrSpaceCast, _)
                    | Op::Select(_)
                    | Op::Phi { .. } => {
                        if seen.insert(u) {
                            work.push(u);
                        }
                        false
                    }
                    Op::Call(_) => {
                        inst.args[0] == me
                            || (1..inst.args.len())
                                .any(|k| inst.args[k] == me && self.captured_by_call(f, u, k - 1))
                    }
                    _ => true,
                };
                if captures {
                    out.push(u);
                }
            }
        }
        out
    }

    /// `findNearestCommonDominator` of two instructions.
    fn common_dominator(&self, f: &Function, uses: &Uses, a: InstId, b: InstId) -> InstId {
        let (ab, bb) = (
            uses.block(a).expect("in a block"),
            uses.block(b).expect("in a block"),
        );
        if ab == bb {
            let insts = &f.block(ab).insts;
            let pos = |x: InstId| insts.iter().position(|&y| y == x);
            return if pos(a) <= pos(b) { a } else { b };
        }
        let mut d = ab;
        while !self.dt.dominates(d, bb) {
            d = self.dt.idom(d).expect("a common dominator");
        }
        if d == ab {
            a
        } else if d == bb {
            b
        } else {
            f.terminator(d).expect("a terminator")
        }
    }

    /// `isPotentiallyReachable` from instruction `a` to `b`.
    fn reachable(&self, f: &Function, uses: &Uses, a: InstId, b: InstId) -> bool {
        let (ab, bb) = (
            uses.block(a).expect("in a block"),
            uses.block(b).expect("in a block"),
        );
        if ab == bb {
            let insts = &f.block(ab).insts;
            let pos = |x: InstId| insts.iter().position(|&y| y == x);
            if pos(a) < pos(b) {
                return true;
            }
        }
        // from the successors of `a`'s block (its own instructions after `a` are not before
        // `b` when `b` is in it)
        let mut work: Vec<BlockId> = f.successors(ab);
        let mut seen: BTreeSet<BlockId> = BTreeSet::new();
        while let Some(x) = work.pop() {
            if !seen.insert(x) {
                continue;
            }
            if x == bb {
                return true;
            }
            if seen.len() > MAX_BLOCKS {
                return true;
            }
            work.extend(f.successors(x));
        }
        false
    }

    /// Whether call `c` may write `object`, an `alloca`.
    pub(super) fn may_write(&self, f: &Function, uses: &Uses, c: InstId, object: InstId) -> bool {
        let Op::Call(call) = &f.inst(c).op else {
            return true;
        };
        let byval = call
            .attrs
            .args
            .iter()
            .any(|a| a.0.iter().any(|x| matches!(x, Attr::ByVal(_))));
        if matches!(call.tail, Tail::Tail | Tail::MustTail) && !byval {
            return false;
        }
        // EarliestEscapeAnalysis
        let caps: Vec<InstId> = self
            .capturing(f, uses, object)
            .into_iter()
            .filter(|&x| uses.block(x).is_some_and(|b| self.dt.is_reachable(b)))
            .collect();
        let earliest = caps
            .iter()
            .copied()
            .reduce(|x, y| self.common_dominator(f, uses, x, y));
        let before = match earliest {
            None => false,
            // isNotInCycle
            Some(e) if e == c => self.reachable(f, uses, c, c),
            Some(e) => self.reachable(f, uses, e, c),
        };
        if before {
            return true;
        }
        let args = f.inst(c).args.clone();
        for (k, a) in args.iter().enumerate().skip(1) {
            if !f.value_type(a).is_ptr() {
                continue;
            }
            if !self.may_alias(f, uses, a, object, earliest) {
                continue;
            }
            if self.reads_only(f, c, k - 1) {
                continue;
            }
            return true;
        }
        false
    }

    /// Whether `p` may point into `object` (BasicAA's `aliasCheck` of their underlying
    /// objects): not another `alloca` or a global, nor an argument of the function; a pointer
    /// loaded or returned by a call only if `object` escaped before (or there).
    fn may_alias(
        &self,
        f: &Function,
        uses: &Uses,
        p: &Value,
        object: InstId,
        earliest: Option<InstId>,
    ) -> bool {
        let mut p = p.clone();
        while let Value::Inst(i) = p {
            match &f.inst(i).op {
                Op::Gep { .. } | Op::Cast(CastOp::BitCast | CastOp::AddrSpaceCast, _) => {
                    p = f.inst(i).args[0].clone()
                }
                _ => break,
            }
        }
        match &p {
            Value::Inst(i) if *i == object => true,
            Value::Inst(i) => match &f.inst(*i).op {
                Op::Alloca { .. } => false,
                // an escape source: `object` captured before or at it
                Op::Load { .. } | Op::Call(_) | Op::Cast(CastOp::IntToPtr, _) => match earliest {
                    None => false,
                    Some(e) => e == *i || self.reachable(f, uses, e, *i),
                },
                _ => true,
            },
            Value::Const(Constant {
                kind: ConstKind::Global(_) | ConstKind::Null,
                ..
            }) => false,
            Value::Arg(_) => false,
            _ => true,
        }
    }
}
