//! Calls in `instcombine` (LLVM's `visitCallBase`), the part of it there is: a pointer argument
//! known not to be null gets `nonnull`, a library function's call what `libcall` makes of it; an `llvm.stackrestore` with nothing to undo goes.
//!
//! Not (yet): `isKnownNonZero` from dominating conditions, `!nonnull` loads, offsets that
//! cannot wrap to null, the rest of `visitCallBase`.

use alloc::string::String;
use alloc::vec::Vec;

use super::{Act, Combiner};
use super::super::simplify::pure_call;
use crate::ir::{Attr, CastOp, ConstKind, Constant, Function, InstId, Op, Type, Value};

/// The intrinsics whose first two arguments commute (`Commutative` in LLVM's `Intrinsics.td`).
const COMMUTATIVE: &[&str] = &[
    "smax", "smin", "umax", "umin", "fma", "fmuladd", "sadd.with.overflow", "uadd.with.overflow",
    "smul.with.overflow", "umul.with.overflow", "sadd.sat", "uadd.sat", "maxnum", "minnum",
    "maximum", "minimum", "maximumnum", "minimumnum",
];

/// LLVM's `MaxAnalysisRecursionDepth`.
const MAX_DEPTH: u32 = 6;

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
        // the arguments marked: no more
        if self.f.inst(i).op != before {
            self.changed = true;
        }
        Act::Nothing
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
        let Op::Call(c) = &mut self.f.inst_mut(i).op else {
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
    pub(super) fn param_has(&self, i: InstId, k: usize, keyword: &str) -> bool {
        let inst = self.f.inst(i);
        let Op::Call(c) = &inst.op else {
            return false;
        };
        if c.attrs.args.get(k).is_some_and(|a| a.get(keyword).is_some()) {
            return true;
        }
        let Value::Const(Constant { kind: ConstKind::Global(n), .. }) = &inst.args[0] else {
            return false;
        };
        self.module
            .functions
            .iter()
            .find(|g| g.name == *n)
            .is_some_and(|g| g.params.get(k).is_some_and(|p| p.attrs.get(keyword).is_some()))
    }

    fn null_defined(&self) -> bool {
        self.f.suffix.iter().any(|a| a == "null_pointer_is_valid")
    }

    /// LLVM's `isKnownNonZero` of a pointer, the part of it there is.
    fn non_null(&self, v: &Value, depth: u32) -> bool {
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
                    Op::Call(c) => {
                        let has = |kw: &str| c.attrs.ret.get(kw).is_some();
                        has("nonnull") || (has("dereferenceable") && space0 && !self.null_defined())
                    }
                    Op::Cast(CastOp::BitCast, _) if depth < MAX_DEPTH => {
                        self.non_null(&inst.args[0], depth + 1)
                    }
                    Op::Gep { flags, .. } if depth < MAX_DEPTH => {
                        (flags.nuw || (flags.inbounds && space0 && !self.null_defined()))
                            && self.non_null(&inst.args[0], depth + 1)
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }
}
