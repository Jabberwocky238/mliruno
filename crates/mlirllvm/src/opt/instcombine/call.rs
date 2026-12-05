//! Calls in `instcombine` (LLVM's `visitCallBase`), the part of it there is: a pointer argument
//! known not to be null (a call or invoke returning `nonnull`, on it or its callee, among others) gets `nonnull`, a library function's call what `libcall` makes of it; an `llvm.stackrestore` with nothing to undo goes.
//!
//! Not (yet): `!nonnull` loads, a phi's incoming values, offsets that
//! cannot wrap to null, the rest of `visitCallBase`.

use alloc::string::String;
use alloc::vec::Vec;

use super::{Act, Combiner};
use super::super::simplify::pure_call;
use crate::ir::{Attr, BinOp, CastOp, ConstKind, Constant, Function, IPred, InstId, Op, Tail, Type, Value};

/// The intrinsics whose first two arguments commute (`Commutative` in LLVM's `Intrinsics.td`).
const COMMUTATIVE: &[&str] = &[
    "smax", "smin", "umax", "umin", "fma", "fmuladd", "sadd.with.overflow", "uadd.with.overflow",
    "smul.with.overflow", "umul.with.overflow", "sadd.sat", "uadd.sat", "maxnum", "minnum",
    "maximum", "minimum", "maximumnum", "minimumnum",
];

/// LLVM's `MaxAnalysisRecursionDepth`.
const MAX_DEPTH: u32 = 6;

/// LLVM's `DomConditionsMaxUses`.
const DOM_CONDITIONS_MAX_USES: usize = 20;

impl Combiner<'_> {
    /// LLVM's `visitCallBase`, the part of it there is: the allocation's size and the arguments
    /// not null marked, then a library function's call simplified.
    pub(super) fn call_base(&mut self, i: InstId) -> Act {
        let mut changed = self.alloc_site(i);
        changed |= self.call_args(i);
        let before = self.f.inst(i).op.clone();
        if let Some(v) = self.libcall(i) {
            // the call's uses replaced, the call erased
            self.replace(i, v);
            self.erase(i);
            return Act::Nothing;
        }
        if changed {
            return Act::Same;
        }
        // the uses of a call of a `returned` argument: the argument's (getReturnedArgOperand)
        if !self.users[i.0 as usize].is_empty()
            && let Op::Call(c) = &self.f.inst(i).op
            && c.tail != Tail::MustTail
        {
            let ty = self.f.inst(i).ty.clone();
            let n = self.f.inst(i).call_args().len();
            if let Some(k) = (0..n).find(|&k| self.param_has(i, k, "returned"))
                && self.f.value_type(&self.arg(i, k + 1)) == ty
            {
                return self.replace(i, self.arg(i, k + 1));
            }
        }
        // the arguments marked: no more
        if self.f.inst(i).op != before {
            self.changed = true;
        }
        Act::Nothing
    }

    /// LLVM's `visitInvokeInst`, the part of `visitCallBase` there is: the allocation's result
    /// and the pointer arguments known not to be null marked.
    pub(super) fn invoke(&mut self, i: InstId) -> Act {
        let mut changed = self.alloc_site(i);
        changed |= self.call_args(i);
        if changed { Act::Same } else { Act::Nothing }
    }

    /// Marks the call's pointer arguments known not to be null `nonnull`.
    fn call_args(&mut self, i: InstId) -> bool {
        let n = self.f.inst(i).args.len();
        let mut marks = Vec::new();
        for k in 0..n - 1 {
            let v = self.arg(i, k + 1);
            if !self.f.value_type(&v).is_ptr() || self.param_has(i, k, "nonnull") {
                continue;
            }
            if self.non_null(&v, 0) {
                marks.push(k);
            }
        }
        if marks.is_empty() {
            return false;
        }
        let (Op::Call(c) | Op::Invoke { call: c, .. }) = &mut self.f.inst_mut(i).op else {
            return false;
        };
        for k in marks {
            while c.attrs.args.len() <= k {
                c.attrs.args.push(Default::default());
            }
            c.attrs.args[k].add(Attr::Other(String::from("nonnull")));
        }
        true
    }

    /// LLVM's `llvm.stackrestore` in `visitCallInst`: gone when its `stacksave` is just above
    /// (no `alloca`, call or other restore between), when another restore follows with none of
    /// them between, or when only a return does.
    pub(super) fn stack_restore(&mut self, i: InstId) -> Act {
        #[derive(PartialEq)]
        enum Class {
            None,
            Restore,
            Effects,
        }
        let classify = |f: &Function, x: InstId| {
            let inst = f.inst(x);
            match &inst.op {
                Op::Alloca { .. } => Class::Effects,
                Op::Call(_) => match &inst.args[0] {
                    Value::Const(Constant { kind: ConstKind::Global(n), .. }) if n.starts_with("llvm.") => {
                        if n.starts_with("llvm.stackrestore.") {
                            Class::Restore
                        } else if pure_call(inst) {
                            Class::None
                        } else {
                            Class::Effects
                        }
                    }
                    _ => Class::Effects,
                },
                _ => Class::None,
            }
        };
        let Some(b) = self.block[i.0 as usize] else { return Act::Nothing };
        let insts = self.f.block(b).insts.clone();
        let at = insts.iter().position(|&x| x == i).unwrap_or(0);
        if let Value::Inst(ss) = self.arg(i, 1)
            && self.block[ss.0 as usize] == Some(b)
            && matches!(&self.f.inst(ss).args.first(), Some(Value::Const(Constant { kind: ConstKind::Global(n), .. })) if n.starts_with("llvm.stacksave."))
            && let Some(from) = insts.iter().position(|&x| x == ss)
            && from < at
            && insts[from + 1..at].iter().all(|&x| match classify(self.f, x) {
                Class::None => true,
                Class::Restore => self.f.inst(x).args.get(1) == Some(&Value::Inst(ss)),
                Class::Effects => false,
            })
        {
            self.erase(i);
            return Act::Nothing;
        }
        for &x in &insts[at + 1..] {
            if self.f.inst(x).op.is_terminator() {
                if matches!(self.f.inst(x).op, Op::Ret | Op::Resume) {
                    self.erase(i);
                }
                return Act::Nothing;
            }
            match classify(self.f, x) {
                Class::None => {}
                Class::Restore => {
                    self.erase(i);
                    return Act::Nothing;
                }
                Class::Effects => return Act::Nothing,
            }
        }
        Act::Nothing
    }

    /// LLVM's `visitVAEndInst` (not `visitCallBase`): with a `va_start` of the list just
    /// above (or a `va_copy` into it, not from it), but other `va_end`s, both go
    /// (`removeTriviallyEmptyRange`).
    pub(super) fn va_end(&mut self, i: InstId) -> Act {
        let Some(b) = self.block[i.0 as usize] else { return Act::Nothing };
        let insts = self.f.block(b).insts.clone();
        let at = insts.iter().position(|&x| x == i).unwrap_or(0);
        let list = self.arg(i, 1);
        let intrinsic = |f: &Function, x: InstId| match (&f.inst(x).op, f.inst(x).args.first()) {
            (Op::Call(_), Some(Value::Const(Constant { kind: ConstKind::Global(n), .. }))) if n.starts_with("llvm.") => Some(n.clone()),
            _ => None,
        };
        for &x in insts[..at].iter().rev() {
            let Some(n) = intrinsic(self.f, x) else { break };
            if n.starts_with("llvm.va_end.") || n.starts_with("llvm.dbg.") || n.starts_with("llvm.pseudoprobe") {
                continue;
            }
            let start = n.starts_with("llvm.va_start.") || (n.starts_with("llvm.va_copy.") && self.f.inst(x).args.get(2) != Some(&list));
            if !start {
                break;
            }
            if self.f.inst(x).args.get(1) == Some(&list) {
                self.erase(x);
                self.erase(i);
                return Act::Nothing;
            }
        }
        Act::Nothing
    }

    /// LLVM's `canonicalizeConstantArg0ToArg1` for a commutative intrinsic: a constant first
    /// argument (and its attributes) swapped with the second.
    pub(super) fn constant_to_rhs(&mut self, i: InstId) -> bool {
        let inst = self.f.inst(i);
        let Value::Const(Constant { kind: ConstKind::Global(n), .. }) = &inst.args[0] else {
            return false;
        };
        let commutative = n
            .strip_prefix("llvm.")
            .and_then(|r| r.rsplit_once('.'))
            .is_some_and(|(base, _)| COMMUTATIVE.contains(&base));
        if !commutative
            || inst.args.len() < 3
            || inst.args[1].as_const().is_none()
            || inst.args[2].as_const().is_some()
        {
            return false;
        }
        let inst = self.f.inst_mut(i);
        inst.args.swap(1, 2);
        if let Op::Call(c) = &mut inst.op {
            while c.attrs.args.len() < 2 {
                c.attrs.args.push(Default::default());
            }
            c.attrs.args.swap(0, 1);
        }
        true
    }

    /// LLVM's `paramHasAttr`: on the call, or on the callee's declaration.
    /// `visitCallInst`'s call in a `nounwind` function marked `nounwind`: whether it was.
    pub(super) fn caller_nounwind(&mut self, i: InstId) -> bool {
        let module = self.module;
        let mine = self.f.suffix.iter().chain(self.f.groups.iter().filter_map(|g| module.attr_groups.get(g)).flatten()).any(|a| a == "nounwind");
        if !mine || super::super::effects::call_is(module, self.f, i, "nounwind") {
            return false;
        }
        if let Value::Const(Constant { kind: ConstKind::Global(n), .. }) = &self.f.inst(i).args[0]
            && module.function(n).is_none()
            && self.cx.function(n, |g| g.suffix.iter().any(|a| a == "nounwind")).unwrap_or(false)
        {
            return false;
        }
        let Op::Call(c) = &mut self.f.inst_mut(i).op else {
            return false;
        };
        c.attrs.func.push(String::from("nounwind"));
        true
    }

    /// Whether call `i` does not capture its argument `k` (`captures(none)`, on it or its
    /// callee's parameter).
    pub(super) fn param_no_capture(&self, i: InstId, k: usize) -> bool {
        let inst = self.f.inst(i);
        let (Op::Call(c) | Op::Invoke { call: c, .. }) = &inst.op else {
            return false;
        };
        let none = |a: &crate::ir::ParamAttrs| {
            matches!(a.get("captures"), Some(crate::ir::Attr::Other(w)) if w == "captures(none)") || a.get("nocapture").is_some()
        };
        if c.attrs.args.get(k).is_some_and(none) {
            return true;
        }
        let Value::Const(Constant { kind: ConstKind::Global(n), .. }) = &inst.args[0] else {
            return false;
        };
        self.cx.function(n, |g| g.params.get(k).is_some_and(|p| none(&p.attrs))).unwrap_or(false)
    }

    /// Whether call `i` only reads memory (LLVM's `onlyReadsMemory`), its callee declared on
    /// the way included.
    pub(super) fn call_reads_only(&self, i: InstId) -> bool {
        if super::super::effects::call_memory(self.module, self.f, i).is_some_and(|(w, _)| !w) {
            return true;
        }
        let Value::Const(Constant { kind: ConstKind::Global(n), .. }) = &self.f.inst(i).args[0] else {
            return false;
        };
        self.module.function(n).is_none()
            && self.cx.function(n, |g| !super::super::effects::memory_effects(&g.suffix).0).unwrap_or(false)
    }

    pub(super) fn param_has(&self, i: InstId, k: usize, keyword: &str) -> bool {
        let inst = self.f.inst(i);
        let (Op::Call(c) | Op::Invoke { call: c, .. }) = &inst.op else {
            return false;
        };
        if c.attrs.args.get(k).is_some_and(|a| a.get(keyword).is_some()) {
            return true;
        }
        let Value::Const(Constant { kind: ConstKind::Global(n), .. }) = &inst.args[0] else {
            return false;
        };
        // the declaration's, and what was inferred of it since (`inferNonMandatoryLibFuncAttrs`)
        let has = |g: &crate::ir::Function| g.params.get(k).is_some_and(|p| p.attrs.get(keyword).is_some());
        self.cx.function(n, has).unwrap_or(false) || self.cx.declared(n, has).unwrap_or(false)
    }

    fn null_defined(&self) -> bool {
        self.f.suffix.iter().any(|a| a == "null_pointer_is_valid")
    }

    /// LLVM's `isKnownNonZero` of a pointer, the part of it there is.
    fn non_null(&self, v: &Value, depth: u32) -> bool {
        self.non_null_operator(v, depth) || self.non_null_dominated(v)
    }

    /// Whether some index of a gep surely moves it (the walk of `isGEPKnownNonNull`): a struct
    /// field not at its start, a constant not zero, a value with a bit known set.
    fn gep_offset_non_zero(&self, elem: &Type, idx: &[Value], mut depth: u32) -> bool {
        let mut t = elem.clone();
        for (k, a) in idx.iter().enumerate() {
            let size = if k == 0 {
                self.layout.size(&t).ok()
            } else {
                let Some((next, is_struct)) = super::gep::step(self.layout, &t, a) else { return false };
                if is_struct {
                    let Some((_, n)) = a.as_const().and_then(super::super::fold::int) else { return false };
                    let Ok((off, _)) = self.layout.offset(&t, &[0, n as i64]) else { return false };
                    if off > 0 {
                        return true;
                    }
                    t = next;
                    continue;
                }
                t = next;
                self.layout.size(&t).ok()
            };
            if size == Some(0) {
                continue;
            }
            if let Some((_, c)) = a.as_const().and_then(super::super::fold::int) {
                if c != 0 {
                    return true;
                }
                continue;
            }
            if depth >= MAX_DEPTH {
                continue;
            }
            depth += 1;
            if matches!(self.f.value_type(a), Type::Int(_)) && self.known(a).min() != 0 {
                return true;
            }
        }
        false
    }

    /// Whether instruction `a` dominates `b`.
    fn inst_dominates(&self, a: InstId, b: InstId) -> bool {
        let (Some(ab), Some(bb)) = (self.block[a.0 as usize], self.block[b.0 as usize]) else {
            return false;
        };
        if ab != bb {
            return self.dt.dominates(ab, bb);
        }
        let insts = &self.f.block(ab).insts;
        let pos = |x: InstId| insts.iter().position(|&y| y == x);
        pos(a) < pos(b)
    }

    /// LLVM's `isKnownNonNullFromDominatingCondition` at the instruction visited: a load or
    /// store through it, or a non-null argument of a call or invoke, dominating; or a
    /// comparison of it with null whose branch's not-null edge dominates.
    fn non_null_dominated(&self, v: &Value) -> bool {
        let users: Vec<InstId> = match v {
            Value::Inst(d) => self.users_of(*d),
            // the users at the start still using it, newest first
            Value::Arg(k) => self
                .arg_users
                .get(*k as usize)
                .map(|u| {
                    u.iter()
                        .rev()
                        .copied()
                        .filter(|&x| !self.dead[x.0 as usize] && self.f.inst(x).args.contains(v))
                        .collect()
                })
                .unwrap_or_default(),
            _ => return false,
        };
        let ctx = self.at;
        let Some(cb) = self.block[ctx.0 as usize] else {
            return false;
        };
        let null_defined = self.null_defined() || !matches!(self.f.value_type(v), Type::Ptr(0));
        for u in users.into_iter().take(DOM_CONDITIONS_MAX_USES) {
            let inst = self.f.inst(u);
            match &inst.op {
                // `paramHasNonNullAttr` (not of undef or poison): `nonnull noundef`, or
                // `dereferenceable` where null is no object; an invoke from its normal edge
                Op::Call(_) | Op::Invoke { .. } => {
                    let nonnull = (1..inst.args.len()).any(|k| {
                        inst.args[k] == *v
                            && ((self.param_has(u, k - 1, "nonnull") && self.param_has(u, k - 1, "noundef"))
                                || (!null_defined && self.param_has(u, k - 1, "dereferenceable")))
                    });
                    let dominates = match inst.op {
                        Op::Invoke { normal, .. } => self.block[u.0 as usize].is_some_and(|b| self.edge_dominates(b, normal, cb)),
                        _ => self.inst_dominates(u, ctx),
                    };
                    if nonnull && dominates {
                        return true;
                    }
                }
                Op::Load { .. } if !null_defined && inst.args[0] == *v => {
                    if self.inst_dominates(u, ctx) {
                        return true;
                    }
                }
                Op::Store { .. } if !null_defined && inst.args[1] == *v => {
                    if self.inst_dominates(u, ctx) {
                        return true;
                    }
                }
                Op::ICmp(pred @ (IPred::Eq | IPred::Ne), _) => {
                    let other = if inst.args[0] == *v { &inst.args[1] } else { &inst.args[0] };
                    if !matches!(other, Value::Const(Constant { kind: ConstKind::Null, .. })) {
                        continue;
                    }
                    let if_true = *pred == IPred::Ne;
                    let mut work = self.users_of(u);
                    let mut seen: Vec<InstId> = work.clone();
                    while let Some(c) = work.pop() {
                        let ci = self.f.inst(c);
                        // through a logical `and` when not null if true
                        let and = match &ci.op {
                            Op::Bin(BinOp::And, _) => true,
                            Op::Select(_) => ci.args[2] == Value::Const(Constant::bool(false)),
                            _ => false,
                        };
                        if if_true && and && self.f.value_type(&Value::Inst(c)) == Type::I1 {
                            for x in self.users_of(c) {
                                if !seen.contains(&x) {
                                    seen.push(x);
                                    work.push(x);
                                }
                            }
                            continue;
                        }
                        if let Op::CondBr(t, e) = ci.op
                            && let Some(b) = self.block[c.0 as usize]
                            && self.edge_dominates(b, if if_true { t } else { e }, cb)
                        {
                            return true;
                        }
                    }
                }
                _ => {}
            }
        }
        false
    }

    fn non_null_operator(&self, v: &Value, depth: u32) -> bool {
        let space0 = matches!(self.f.value_type(v), Type::Ptr(0));
        match v {
            Value::Const(Constant {
                kind: ConstKind::Global(name),
                ..
            }) => {
                let weak = |l: &Option<String>| l.as_deref() == Some("extern_weak");
                let global = self
                    .module
                    .globals
                    .iter()
                    .find(|g| g.name == *name)
                    .map(|g| {
                        (
                            weak(&g.linkage),
                            g.prefix.iter().any(|p| p.starts_with("addrspace")),
                        )
                    });
                let function = || {
                    self.module
                        .functions
                        .iter()
                        .find(|f| f.name == *name)
                        .map(|f| (weak(&f.linkage), false))
                };
                match global.or_else(function) {
                    Some((weak, other_space)) => !weak && !other_space,
                    // a function with a body, out of the module while the passes run: never
                    // extern_weak
                    None => true,
                }
            }
            Value::Arg(k) => {
                let Some(p) = self.f.params.get(*k as usize) else {
                    return false;
                };
                let attr = |kw: &str| p.attrs.get(kw).is_some();
                let deref = p
                    .attrs
                    .get("dereferenceable")
                    .is_some_and(|a| !matches!(a, Attr::Other(w) if w == "dereferenceable(0)"));
                attr("nonnull")
                    || ((deref || p.attrs.0.iter().any(|a| matches!(a, Attr::ByVal(_))))
                        && space0
                        && !self.null_defined())
            }
            Value::Inst(d) => {
                let inst = self.f.inst(*d);
                match &inst.op {
                    Op::Alloca { addrspace, .. } => *addrspace == 0 && !self.null_defined(),
                    Op::Call(c) | Op::Invoke { call: c, .. } => {
                        // on the call or its callee (`hasRetAttr`)
                        let callee = match &inst.args[0] {
                            Value::Const(Constant { kind: ConstKind::Global(n), .. }) => self.module.functions.iter().find(|g| g.name == *n),
                            _ => None,
                        };
                        let has = |kw: &str| c.attrs.ret.get(kw).is_some() || callee.is_some_and(|g| g.ret_attrs.get(kw).is_some());
                        has("nonnull") || (has("dereferenceable") && space0 && !self.null_defined())
                    }
                    Op::Select(_) if depth < MAX_DEPTH => {
                        self.non_null(&inst.args[1], depth + 1)
                            && self.non_null(&inst.args[2], depth + 1)
                    }
                    Op::Cast(CastOp::BitCast, _) if depth < MAX_DEPTH => {
                        self.non_null(&inst.args[0], depth + 1)
                    }
                    Op::Gep { flags, elem } if depth < MAX_DEPTH => {
                        // `isGEPKnownNonNull`: null only from null by a zero offset
                        if !(flags.nuw || (flags.inbounds && space0 && !self.null_defined())) {
                            return false;
                        }
                        if self.non_null(&inst.args[0], depth + 1) {
                            return true;
                        }
                        self.gep_offset_non_zero(elem, &inst.args[1..], depth + 1)
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn invoke_result_nonnull() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/invokeret.ll"), include_str!("../../../tests/opt/instcombine/invokeret.expected.ll"));
    }
}
