//! Whether a value is never poison (LLVM's `isGuaranteedNotToBePoison` of `ValueTracking`), as
//! far as the passes here ask it: a `phi` that merges a value with `undef` becomes that value
//! only if the value is never poison.
//!
//! What it knows, as LLVM does: constants other than `undef` / `poison` and constant
//! expressions; a parameter `noundef` or `dereferenceable`; an `alloca`; an instruction that
//! cannot make poison (no `nsw` / `nuw` / `exact` / `inbounds` / fast-math flag, a shift by an
//! amount in range, no `fptosi`, ...) of operands never poison; a `phi` of incoming values never
//! poison; a call `noundef`; a value the program is undefined for if it were poison (a branch on
//! it, a pointer loaded through, a divisor in its block or a block it falls into); an integer a
//! dominating branch or `switch` is on.

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use super::dom::DomTree;
use crate::ir::{Attr, BinOp, BlockId, CastOp, ConstKind, Constant, Function, InstId, Op, Type, Value};

/// LLVM's `MaxAnalysisRecursionDepth`.
const MAX_DEPTH: u32 = 6;
/// How many instructions `undefined_if_poison` looks at.
const SCAN_LIMIT: u32 = 32;

/// A function and where its instructions are, to ask about its values.
pub struct Facts<'f> {
    f: &'f Function,
    dt: &'f DomTree,
    /// Each instruction's block and place there; `None` for one in no block.
    at: Vec<Option<(BlockId, u32)>>,
}

impl<'f> Facts<'f> {
    pub fn new(f: &'f Function, dt: &'f DomTree) -> Facts<'f> {
        let mut at = vec![None; f.insts.len()];
        for &b in &f.layout {
            for (k, &i) in f.block(b).insts.iter().enumerate() {
                at[i.0 as usize] = Some((b, k as u32));
            }
        }
        Facts { f, dt, at }
    }

    pub fn block_of(&self, i: InstId) -> Option<BlockId> {
        self.at[i.0 as usize].map(|(b, _)| b)
    }

    /// Whether the instruction `a` dominates `b` (in one block, comes first).
    pub fn inst_dominates(&self, a: InstId, b: InstId) -> bool {
        match (self.at[a.0 as usize], self.at[b.0 as usize]) {
            (Some((ba, ka)), Some((bb, kb))) if ba == bb => ka < kb || !self.dt.is_reachable(bb),
            (Some((ba, _)), Some((bb, _))) => self.dt.dominates(ba, bb),
            _ => false,
        }
    }

    /// Whether `v` is never poison, at `ctx` (the instruction where it is asked, if any).
    pub fn not_poison(&self, v: &Value, ctx: Option<InstId>) -> bool {
        self.check(v, ctx, 0)
    }

    fn check(&self, v: &Value, ctx: Option<InstId>, depth: u32) -> bool {
        if depth >= MAX_DEPTH {
            return false;
        }
        match v {
            Value::Arg(n) => {
                let attrs = &self.f.params[*n as usize].attrs;
                if attrs.has(&Attr::NoUndef) || attrs.0.iter().any(|a| matches!(a, Attr::Other(s) if s.starts_with("dereferenceable"))) {
                    return true;
                }
            }
            Value::Const(c) => return const_not_poison(c),
            Value::Inst(i) => {
                if self.inst_not_poison(*i, depth) {
                    return true;
                }
            }
        }
        if self.undefined_if_poison(v) {
            return true;
        }
        // an integer a dominating branch or switch is on, or that its condition propagates
        let Some(ctx) = ctx else { return false };
        let Some(b) = self.block_of(ctx) else { return false };
        if !self.dt.is_reachable(b) || !self.f.value_type(v).is_int() {
            return false;
        }
        let mut dom = self.dt.idom(b);
        while let Some(d) = dom {
            if let Some(t) = self.f.terminator(d) {
                let t = self.f.inst(t);
                if matches!(t.op, Op::CondBr(..) | Op::Switch { .. }) {
                    let cond = &t.args[0];
                    if cond == v {
                        return true;
                    }
                    if let Value::Inst(c) = cond {
                        let ci = self.f.inst(*c);
                        if ci.args.iter().enumerate().any(|(k, a)| a == v && propagates_poison(&ci.op, k)) {
                            return true;
                        }
                    }
                }
            }
            dom = self.dt.idom(d);
        }
        false
    }

    /// Whether `v` is never undef nor poison, at `ctx` (LLVM's `isGuaranteedNotToBeUndefOrPoison`,
    /// as `freeze` asks it).
    pub fn not_undef_or_poison(&self, v: &Value, ctx: Option<InstId>) -> bool {
        self.check_undef(v, ctx, 0)
    }

    fn check_undef(&self, v: &Value, ctx: Option<InstId>, depth: u32) -> bool {
        if depth >= MAX_DEPTH {
            return false;
        }
        match v {
            Value::Arg(n) => {
                let attrs = &self.f.params[*n as usize].attrs;
                if attrs.has(&Attr::NoUndef) || attrs.0.iter().any(|a| matches!(a, Attr::Other(s) if s.starts_with("dereferenceable"))) {
                    return true;
                }
            }
            Value::Const(c) => return const_not_poison(c),
            Value::Inst(i) => {
                let inst = self.f.inst(*i);
                match &inst.op {
                    Op::Alloca { .. } | Op::Freeze => return true,
                    Op::Call(c) if c.attrs.ret.has(&Attr::NoUndef) => return true,
                    _ => {}
                }
                if !can_create_poison(&inst.op, &inst.args) {
                    let defined = if let Op::Phi { blocks, .. } = &inst.op {
                        inst.args.iter().zip(blocks).all(|(a, &b)| *a == Value::Inst(*i) || self.check_undef(a, self.f.terminator(b), depth + 1))
                    } else {
                        inst.args.iter().all(|a| self.check_undef(a, ctx, depth + 1))
                    };
                    if defined {
                        return true;
                    }
                }
            }
        }
        if self.undefined_if_undef(v) {
            return true;
        }
        // an integer a dominating branch or switch is on
        let Some(ctx) = ctx else { return false };
        let Some(b) = self.block_of(ctx) else { return false };
        if !self.dt.is_reachable(b) || !self.f.value_type(v).is_int() {
            return false;
        }
        let mut dom = self.dt.idom(b);
        while let Some(d) = dom {
            if let Some(t) = self.f.terminator(d)
                && matches!(self.f.inst(t).op, Op::CondBr(..) | Op::Switch { .. })
                && self.f.inst(t).args[0] == *v
            {
                return true;
            }
            dom = self.dt.idom(d);
        }
        false
    }

    /// Whether the program is undefined if `v` were undef or poison (LLVM's
    /// `programUndefinedIfUndefOrPoison` not only of poison): a use in its block after it that
    /// must be well defined (`handleGuaranteedWellDefinedOps`), before an instruction that may
    /// not go on to the next.
    fn undefined_if_undef(&self, v: &Value) -> bool {
        let (b, from) = match v {
            Value::Inst(i) => match self.at[i.0 as usize] {
                Some((b, k)) => (b, k as usize + 1),
                None => return false,
            },
            Value::Arg(_) => match self.f.entry() {
                Some(e) => (e, 0),
                None => return false,
            },
            Value::Const(_) => return false,
        };
        let mut limit = SCAN_LIMIT;
        for &i in &self.f.block(b).insts[from..] {
            limit -= 1;
            if limit == 0 {
                break;
            }
            let inst = self.f.inst(i);
            // the divisor is not of these
            let ops = if matches!(inst.op, Op::Bin(BinOp::UDiv | BinOp::SDiv | BinOp::URem | BinOp::SRem, _)) { Vec::new() } else { must_not_be_poison(self.f, &inst.op, &inst.args) };
            if ops.contains(&v) {
                return true;
            }
            if !transfers(&inst.op) {
                break;
            }
        }
        false
    }

    fn inst_not_poison(&self, i: InstId, depth: u32) -> bool {
        let inst = self.f.inst(i);
        match &inst.op {
            Op::Alloca { .. } | Op::Freeze => return true,
            Op::Call(c) if c.attrs.ret.has(&Attr::NoUndef) => return true,
            _ => {}
        }
        if can_create_poison(&inst.op, &inst.args) {
            return false;
        }
        if let Op::Phi { blocks, .. } = &inst.op {
            return inst.args.iter().zip(blocks).all(|(a, &b)| *a == Value::Inst(i) || self.check(a, self.f.terminator(b), depth + 1));
        }
        inst.args.iter().all(|a| self.check(a, None, depth + 1))
    }

    /// Whether the program is undefined if `v` were poison: a use that must not be poison
    /// (LLVM's `mustTriggerUB`) in its block after it, or in the blocks it falls into one by
    /// one, before an instruction that may not go on to the next; through what it makes poison.
    pub fn undefined_if_poison(&self, v: &Value) -> bool {
        let (mut b, mut from) = match v {
            Value::Inst(i) => match self.at[i.0 as usize] {
                Some((b, k)) => (b, k as usize + 1),
                None => return false,
            },
            Value::Arg(_) => match self.f.entry() {
                Some(e) => (e, 0),
                None => return false,
            },
            Value::Const(_) => return false,
        };
        let mut poison: Vec<Value> = vec![v.clone()];
        let mut visited = BTreeSet::new();
        visited.insert(b);
        let mut limit = SCAN_LIMIT;
        loop {
            for &i in &self.f.block(b).insts[from..] {
                limit -= 1;
                if limit == 0 {
                    return false;
                }
                let inst = self.f.inst(i);
                if must_not_be_poison(self.f, &inst.op, &inst.args).iter().any(|a| poison.contains(a)) {
                    return true;
                }
                if !transfers(&inst.op) {
                    return false;
                }
                if inst.args.iter().enumerate().any(|(k, a)| poison.contains(a) && propagates_poison(&inst.op, k)) || matches!(inst.op, Op::Select(_)) && poison.contains(&inst.args[1]) && poison.contains(&inst.args[2]) {
                    poison.push(Value::Inst(i));
                }
            }
            let succs = self.f.successors(b);
            let [next] = succs[..] else { return false };
            if !visited.insert(next) {
                return false;
            }
            b = next;
            from = self.f.block(b).insts.iter().take_while(|&&i| self.f.is_phi(i)).count();
        }
    }
}

/// Whether a constant is never poison: not `undef` / `poison`, nor a vector holding one, nor a
/// constant expression (but a vector splat of a number).
fn const_not_poison(c: &Constant) -> bool {
    match &c.kind {
        ConstKind::Undef | ConstKind::Poison | ConstKind::Metadata(_) => false,
        ConstKind::Int(_) | ConstKind::Float(_) | ConstKind::Null | ConstKind::Global(_) => true,
        ConstKind::Splat(e) => matches!(e.kind, ConstKind::Int(_) | ConstKind::Float(_)),
        ConstKind::Zero | ConstKind::Str(_) => matches!(c.ty, Type::Vector { .. }),
        ConstKind::Aggregate(es) => matches!(c.ty, Type::Vector { .. }) && es.iter().all(|e| matches!(e.kind, ConstKind::Int(_) | ConstKind::Float(_) | ConstKind::Null | ConstKind::Zero)),
        _ => false,
    }
}

/// Whether an instruction may make poison of operands that are not (LLVM's `canCreatePoison`,
/// flags considered).
fn can_create_poison(op: &Op, args: &[Value]) -> bool {
    let in_range = |amount: &Value, ty: &Type| match (amount.as_int(), ty.int_bits()) {
        (Some(n), Some(w)) => n < u128::from(w),
        _ => false,
    };
    match op {
        Op::Bin(b, flags) => {
            let i = flags.int;
            if i.nuw || i.nsw || i.exact || i.disjoint || !flags.fmf.is_empty() && (flags.fmf.nnan || flags.fmf.ninf) {
                return true;
            }
            match b {
                BinOp::Shl | BinOp::LShr | BinOp::AShr => match &args[1] {
                    Value::Const(c) => !in_range(&args[1], &c.ty),
                    _ => true,
                },
                _ => false,
            }
        }
        Op::Cast(c, flags) => flags.int.nuw || flags.int.nsw || flags.nneg || matches!(c, CastOp::FPToSI | CastOp::FPToUI | CastOp::AddrSpaceCast) || flags.fmf.nnan || flags.fmf.ninf,
        Op::FNeg(fmf) | Op::FCmp(_, fmf) | Op::Select(fmf) | Op::Phi { fmf, .. } => fmf.nnan || fmf.ninf,
        Op::ICmp(_, samesign) => *samesign,
        Op::Gep { flags, .. } => flags.inbounds || flags.nusw || flags.nuw,
        Op::ExtractValue(_) | Op::InsertValue(_) | Op::Freeze => false,
        Op::ExtractElement | Op::InsertElement => true,
        Op::Call(c) => !c.attrs.ret.has(&Attr::NoUndef),
        _ => true,
    }
}

/// `op` without what makes poison: `nuw` / `nsw` / `exact` / `disjoint` / `nneg` /
/// `samesign`, a gep's `inbounds` / `nusw` / `nuw`, `nnan` / `ninf` (LLVM's
/// `dropPoisonGeneratingAnnotations`).
pub fn without_poison_flags(op: &Op) -> Op {
    let mut op = op.clone();
    let fmf = |m: &mut crate::ir::FastMath| {
        m.nnan = false;
        m.ninf = false;
    };
    match &mut op {
        Op::Bin(_, f) | Op::Cast(_, f) => {
            f.int = Default::default();
            f.nneg = false;
            fmf(&mut f.fmf);
        }
        Op::ICmp(_, samesign) => *samesign = false,
        Op::Gep { flags, .. } => *flags = Default::default(),
        Op::FNeg(m) | Op::FCmp(_, m) | Op::Select(m) | Op::Phi { fmf: m, .. } => fmf(m),
        _ => {}
    }
    op
}

/// LLVM's `canCreateUndefOrPoison` not considering flags.
pub fn can_create_poison_unflagged(op: &Op, args: &[Value]) -> bool {
    can_create_poison(&without_poison_flags(op), args)
}

/// Whether poison in operand `k` makes the result poison (LLVM's `propagatesPoison`).
pub fn propagates_poison(op: &Op, k: usize) -> bool {
    match op {
        Op::Freeze | Op::Phi { .. } | Op::Invoke { .. } | Op::Call(_) => false,
        Op::Select(_) => k == 0,
        Op::ICmp(..) | Op::FCmp(..) | Op::Gep { .. } | Op::Bin(..) | Op::FNeg(_) | Op::Cast(..) => true,
        _ => false,
    }
}

/// The operands an instruction is undefined for if poison (LLVM's
/// `handleGuaranteedNonPoisonOps`): a pointer accessed, a branch's condition, a divisor, an
/// argument `noundef`, an indirect callee.
fn must_not_be_poison<'a>(f: &Function, op: &Op, args: &'a [Value]) -> Vec<&'a Value> {
    match op {
        Op::Store { .. } => vec![&args[1]],
        Op::Load { .. } | Op::AtomicRmw { .. } | Op::CmpXchg { .. } => vec![&args[0]],
        Op::CondBr(..) | Op::Switch { .. } => vec![&args[0]],
        Op::Ret if f.ret_attrs.has(&Attr::NoUndef) => args.iter().collect(),
        Op::Bin(BinOp::UDiv | BinOp::SDiv | BinOp::URem | BinOp::SRem, _) => vec![&args[1]],
        Op::Call(c) | Op::Invoke { call: c, .. } => {
            let mut out = Vec::new();
            if !matches!(args[0], Value::Const(_)) {
                out.push(&args[0]);
            }
            let bundled = c.bundles.operands();
            for (k, a) in args[1..args.len() - bundled].iter().enumerate() {
                if c.attrs.args.get(k).is_some_and(|p| p.has(&Attr::NoUndef)) {
                    out.push(a);
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

/// Whether an instruction surely goes on to the next (LLVM's
/// `isGuaranteedToTransferExecutionToSuccessor`): not a return, `unreachable`, a call that may
/// not return or may throw.
fn transfers(op: &Op) -> bool {
    !matches!(op, Op::Ret | Op::Unreachable | Op::Resume | Op::Call(_) | Op::Invoke { .. })
}

/// Whether `v` is never poison by what it is alone (LLVM's `isGuaranteedNotToBePoison` with
/// no context): a constant, an argument `noundef` / `dereferenceable`, an instruction that
/// cannot make poison of operands that are not, a call `noundef`.
fn plainly_not_poison(f: &Function, v: &Value, depth: u32) -> bool {
    match v {
        Value::Const(c) => const_not_poison(c),
        Value::Arg(n) => {
            let attrs = &f.params[*n as usize].attrs;
            attrs.has(&Attr::NoUndef) || attrs.0.iter().any(|a| matches!(a, Attr::Other(s) if s.starts_with("dereferenceable")))
        }
        Value::Inst(i) => {
            let inst = f.inst(*i);
            match &inst.op {
                Op::Alloca { .. } | Op::Freeze => true,
                Op::Call(c) if c.attrs.ret.has(&Attr::NoUndef) => true,
                Op::Phi { .. } | Op::Call(_) | Op::Invoke { .. } | Op::Load { .. } => false,
                op => depth < MAX_DEPTH && !can_create_poison(op, &inst.args) && inst.args.iter().all(|a| plainly_not_poison(f, a, depth + 1)),
            }
        }
    }
}

/// LLVM's `directlyImpliesPoison`.
fn directly_implies_poison(f: &Function, assumed: &Value, v: &Value, depth: u32) -> bool {
    if assumed == v {
        return true;
    }
    if depth >= 2 {
        return false;
    }
    let Value::Inst(i) = v else { return false };
    let inst = f.inst(*i);
    inst.args.iter().enumerate().any(|(k, a)| propagates_poison(&inst.op, k) && directly_implies_poison(f, assumed, a, depth + 1))
}

/// Whether `v` is poison when `assumed` is (LLVM's `impliesPoison`).
pub fn implies_poison(f: &Function, assumed: &Value, v: &Value) -> bool {
    fn go(f: &Function, assumed: &Value, v: &Value, depth: u32) -> bool {
        if plainly_not_poison(f, assumed, 0) || directly_implies_poison(f, assumed, v, 0) {
            return true;
        }
        if depth >= 2 {
            return false;
        }
        let Value::Inst(i) = assumed else { return false };
        let inst = f.inst(*i);
        !can_create_poison(&inst.op, &inst.args) && inst.args.iter().all(|a| go(f, a, v, depth + 1))
    }
    go(f, assumed, v, 0)
}
