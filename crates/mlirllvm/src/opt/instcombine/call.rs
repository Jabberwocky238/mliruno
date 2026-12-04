//! Calls in `instcombine` (LLVM's `visitCallBase`), the part of it there is: a pointer argument
//! known not to be null gets `nonnull`.
//!
//! Not (yet): `isKnownNonZero` from dominating conditions, `!nonnull` loads, offsets that
//! cannot wrap to null, the rest of `visitCallBase`.

use alloc::string::String;
use alloc::vec::Vec;

use super::{Act, Combiner};
use crate::ir::{Attr, CastOp, ConstKind, Constant, InstId, Op, Type, Value};

/// LLVM's `MaxAnalysisRecursionDepth`.
const MAX_DEPTH: u32 = 6;

impl Combiner<'_> {
    /// Marks the call's pointer arguments known not to be null `nonnull`.
    pub(super) fn call_args(&mut self, i: InstId) -> Act {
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
            return Act::Nothing;
        }
        let Op::Call(c) = &mut self.f.inst_mut(i).op else {
            return Act::Nothing;
        };
        for k in marks {
            while c.attrs.args.len() <= k {
                c.attrs.args.push(Default::default());
            }
            c.attrs.args[k].add(Attr::Other(String::from("nonnull")));
        }
        Act::Same
    }

    fn param_has(&self, i: InstId, k: usize, keyword: &str) -> bool {
        let Op::Call(c) = &self.f.inst(i).op else {
            return false;
        };
        c.attrs
            .args
            .get(k)
            .is_some_and(|a| a.get(keyword).is_some())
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
                    // the function being combined, taken out of the module
                    None => *name == self.f.name,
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
