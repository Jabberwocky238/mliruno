//! `alloca` in `instcombine` (LLVM's `visitAllocaInst`), the part of it there is: an `alloca`
//! written only by one `memcpy` / `memmove` from a constant global, and otherwise only read,
//! is that global (`isOnlyCopiedFromConstantMemory`; a call that does not capture it and only
//! reads it reads, a byval argument too); one of a constant count is one of an
//! array (`simplifyAllocaArraySize`).
//!
//! Not (yet): zero-sized `alloca`s, a source global whose alignment would have to be raised,
//! `addrspace` casts.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use super::{Act, Combiner};
use crate::ir::{CastOp, ConstKind, Constant, Inst, InstId, Op, Type, Value};

/// LLVM's `MaxCopiedFromConstantUsers`.
const MAX_USERS: usize = 300;

impl Combiner<'_> {
    pub(super) fn alloca(&mut self, a: InstId) -> Act {
        // simplifyAllocaArraySize: a count of 1 is none; a constant one is an array, the new
        // alloca named while the old one still has its name
        if let Some(n) = self.f.inst(a).args.first().and_then(Value::as_int) {
            if n == 1 {
                self.f.inst_mut(a).args.clear();
                return Act::Same;
            }
            if n <= u128::from(u64::MAX)
                && let Op::Alloca { elem, align, addrspace, inalloca } = &self.f.inst(a).op
            {
                let op = Op::Alloca { elem: Type::Array(n as u64, Box::new(elem.clone())), align: *align, addrspace: *addrspace, inalloca: *inalloca };
                let name = self.f.inst(a).name.clone().map(|n| self.f.unique_name(&n, &mut self.f.names()));
                let new = Inst { op, ty: self.f.inst(a).ty.clone(), args: Vec::new(), name };
                let n = self.insert(new, a);
                self.f.inst_mut(a).name = None;
                return self.replace(a, Value::Inst(n));
            }
        }
        let Some((copy, lifetimes)) = self.only_copied(a) else {
            return Act::Nothing;
        };
        let Op::Alloca {
            elem,
            align,
            addrspace,
            ..
        } = &self.f.inst(a).op
        else {
            return Act::Nothing;
        };
        let src = self.arg(copy, 2);
        let Value::Const(Constant {
            kind: ConstKind::Global(name),
            ..
        }) = &src
        else {
            return Act::Nothing;
        };
        let Some(g) = self.module.globals.iter().find(|g| g.name == *name) else {
            return Act::Nothing;
        };
        if !g.constant
            || g.is_declaration()
            || *addrspace != 0
            || g.prefix.iter().any(|p| p.starts_with("addrspace"))
        {
            return Act::Nothing;
        }
        // the global as aligned as the alloca, and as large
        let want = match align {
            Some(x) => *x,
            None => self.layout.align(elem).unwrap_or(u64::MAX),
        };
        if g.align.is_none_or(|x| x < want) {
            return Act::Nothing;
        }
        let count = match self.f.inst(a).args.first() {
            None => 1,
            Some(v) => match v.as_int() {
                Some(n) => n as u64,
                None => return Act::Nothing,
            },
        };
        let (Ok(size), Ok(have)) = (self.layout.size(elem), self.layout.size(&g.ty)) else {
            return Act::Nothing;
        };
        if size.checked_mul(count).is_none_or(|s| s > have) {
            return Act::Nothing;
        }
        for l in lifetimes {
            self.erase(l);
        }
        let act = self.replace(a, src);
        self.erase(copy);
        act
    }

    /// The one `memcpy` / `memmove` into `a` from constant memory, and its lifetime markers,
    /// when everything else only reads it.
    fn only_copied(&self, a: InstId) -> Option<(InstId, Vec<InstId>)> {
        let mut copy = None;
        let mut lifetimes = Vec::new();
        let mut work = vec![(a, false)];
        let mut seen: Vec<(InstId, bool)> = Vec::new();
        while let Some((v, offset)) = work.pop() {
            if seen.contains(&(v, offset)) {
                continue;
            }
            seen.push((v, offset));
            if seen.len() > MAX_USERS {
                return None;
            }
            for u in self.users_of(v) {
                let inst = self.f.inst(u);
                match &inst.op {
                    Op::Load {
                        volatile, atomic, ..
                    } => {
                        if *volatile || atomic.is_some() {
                            return None;
                        }
                    }
                    Op::Phi { .. } | Op::Select(_) => work.push((u, true)),
                    Op::Cast(CastOp::BitCast, _) => work.push((u, offset)),
                    Op::Gep { .. } => {
                        let zero = inst.args[1..].iter().all(|x| x.as_int() == Some(0));
                        work.push((u, offset || !zero));
                    }
                    Op::Call(_) => {
                        let callee = match &inst.args[0] {
                            Value::Const(Constant {
                                kind: ConstKind::Global(n),
                                ..
                            }) => n.as_str(),
                            _ => return None,
                        };
                        if callee.starts_with("llvm.lifetime.") {
                            lifetimes.push(u);
                            continue;
                        }
                        let transfer = ["llvm.memcpy.", "llvm.memmove.", "llvm.memcpy.inline."]
                            .iter()
                            .any(|p| callee.starts_with(p));
                        if !transfer {
                            // a call that does not capture it and only reads it: a load (a
                            // byval argument is a copy, neither written nor captured)
                            let ks: Vec<usize> = (1..inst.args.len()).filter(|&k| inst.args[k] == Value::Inst(v)).collect();
                            if ks.iter().all(|&k| {
                                let byval = self.param_has(u, k - 1, "byval");
                                (byval || self.param_no_capture(u, k - 1)) && (byval || self.call_reads_only(u) || self.param_has(u, k - 1, "readonly") || self.param_has(u, k - 1, "readnone"))
                            }) {
                                continue;
                            }
                            return None;
                        }
                        if inst.args.get(4).and_then(Value::as_int) != Some(0) {
                            return None;
                        }
                        // the alloca as the source: a read
                        if inst.args[1] != Value::Inst(v) {
                            continue;
                        }
                        if copy.is_some() || offset {
                            return None;
                        }
                        copy = Some(u);
                    }
                    _ => return None,
                }
            }
        }
        // the source must be constant memory, checked by the caller
        copy.map(|c| (c, lifetimes))
    }
}
