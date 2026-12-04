//! `memcpy` / `memmove` in `instcombine` (LLVM's `visitCallInst` on a `MemTransferInst` and
//! `SimplifyAnyMemTransfer`): one of no bytes, or from itself, goes; the pointers' known
//! alignments go into their `align`s; one into constant memory or from an `alloca` nothing
//! else uses does nothing; one of 1, 2, 4 or 8 bytes is a load and a store; a `memmove` from a
//! constant global is a `memcpy`.
//!
//! A `memset` likewise (`SimplifyAnyMemSet`): its alignment, constant memory or an `undef`
//! fill, a store of 1, 2, 4 or 8 bytes.
//!
//! Not (yet): the atomic and `.inline` forms, null pointers, a global's preferred
//! alignment where it has none written.

use alloc::vec;

use super::{Act, Combiner, is_undef};
use crate::ir::{Attr, CastOp, ConstKind, Constant, Inst, InstId, Op, Type, Value};

/// LLVM's `MaxAnalysisRecursionDepth`, for the alignment of a pointer.
const MAX_DEPTH: u32 = 6;

/// LLVM's `Value::MaximumAlignment`.
const MAX_ALIGN: u64 = 1 << 32;

/// The lowest set bit of `x` (`MAX_ALIGN` for 0).
fn low_bit(x: u64) -> u64 {
    if x == 0 {
        MAX_ALIGN
    } else {
        core::cmp::min(1 << x.trailing_zeros(), MAX_ALIGN)
    }
}

impl Combiner<'_> {
    /// A call of `llvm.memcpy.*` / `llvm.memmove.*` (`callee`).
    pub(super) fn mem_transfer(&mut self, i: InstId, callee: &str) -> Act {
        let memmove = callee.starts_with("llvm.memmove.");
        let len = self.arg(i, 3).as_int();
        if len == Some(0) {
            self.erase(i);
            return Act::Nothing;
        }
        if self.arg(i, 4).as_int() != Some(0) {
            return Act::Nothing;
        }
        // memmove(x, x, n)
        if self.arg(i, 1) == self.arg(i, 2) {
            self.erase(i);
            return Act::Nothing;
        }
        // the known alignments, the destination's first
        for k in [0, 1] {
            let known = self.known_align(&self.arg(i, k + 1), 0);
            let have = self.param_align(i, k);
            if have.is_none_or(|a| a < known) {
                self.set_param_align(i, k, known);
                return Act::Same;
            }
        }
        // into constant memory, or from an alloca nothing else uses: a no-op
        if self.constant_memory(&self.arg(i, 1)) || self.undef_source(&self.arg(i, 2)) {
            self.set_arg(i, 3, Value::Const(Constant::int(self.len_width(i), 0)));
            return Act::Same;
        }
        if let Some(n) = len
            && matches!(n, 1 | 2 | 4 | 8)
        {
            let ty = Type::Int(n as u32 * 8);
            let (src_align, dst_align) = (self.param_align(i, 1), self.param_align(i, 0));
            let load = Inst {
                op: Op::Load {
                    align: src_align,
                    volatile: false,
                    atomic: None,
                },
                ty: ty.clone(),
                args: vec![self.arg(i, 2)],
                name: None,
            };
            let l = self.insert(load, i);
            let store = Inst {
                op: Op::Store {
                    align: dst_align,
                    volatile: false,
                    atomic: None,
                },
                ty: Type::Void,
                args: vec![Value::Inst(l), self.arg(i, 1)],
                name: None,
            };
            let s = self.insert(store, i);
            self.push(l);
            self.push(s);
            self.set_arg(i, 3, Value::Const(Constant::int(self.len_width(i), 0)));
            return Act::Same;
        }
        // memmove from a constant global: memcpy
        if memmove
            && let Value::Const(Constant {
                kind: ConstKind::Global(name),
                ..
            }) = self.arg(i, 2)
            && self
                .module
                .globals
                .iter()
                .any(|g| g.name == name && g.constant)
        {
            let new = callee.replacen("llvm.memmove.", "llvm.memcpy.", 1);
            if let Op::Call(c) = &self.f.inst(i).op {
                self.declare(&new, &c.fty);
            }
            self.set_arg(i, 0, Value::Const(Constant::global(new)));
            return Act::Same;
        }
        // LibCallSimplifier's optimizeMemCpy / optimizeMemMove
        if self.annotate(i) {
            self.changed = true;
        }
        Act::Nothing
    }

    /// A call of `llvm.memset.*` not of no bytes nor volatile (LLVM's `SimplifyAnyMemSet`): the
    /// destination's known alignment into its `align`; one into constant memory, or of an
    /// `undef`, does nothing; one of 1, 2, 4 or 8 bytes of a constant is a store.
    pub(super) fn mem_set(&mut self, i: InstId) -> Option<Act> {
        let known = self.known_align(&self.arg(i, 1), 0);
        let have = self.param_align(i, 0);
        if have.is_none_or(|a| a < known) {
            self.set_param_align(i, 0, known);
            return Some(Act::Same);
        }
        if self.constant_memory(&self.arg(i, 1)) || is_undef(&self.arg(i, 2)) {
            self.set_arg(i, 3, Value::Const(Constant::int(self.len_width(i), 0)));
            return Some(Act::Same);
        }
        let n = self.arg(i, 3).as_int()?;
        let fill = self.arg(i, 2);
        let (Some(c), Type::Int(8)) = (fill.as_int(), self.f.value_type(&fill)) else {
            return None;
        };
        if !matches!(n, 1 | 2 | 4 | 8) {
            return None;
        }
        let byte = c & 0xff;
        let splat = (0..n).fold(0u128, |a, _| (a << 8) | byte);
        let store = Inst {
            op: Op::Store {
                align: Some(have.unwrap_or(1)),
                volatile: false,
                atomic: None,
            },
            ty: Type::Void,
            args: vec![
                Value::Const(Constant::int(n as u32 * 8, splat)),
                self.arg(i, 1),
            ],
            name: None,
        };
        let s = self.insert(store, i);
        self.push(s);
        self.set_arg(i, 3, Value::Const(Constant::int(self.len_width(i), 0)));
        Some(Act::Same)
    }

    /// LLVM's `annotateNonNullAndDereferenceable` of both pointers: `noundef nonnull` when the
    /// length is a constant or not zero, and `dereferenceable` by a constant length.
    fn annotate(&mut self, i: InstId) -> bool {
        let len = self.arg(i, 3);
        let bytes = match len.as_int() {
            Some(n) => Some(n as u64),
            None if self.known(&len).one != 0 => None,
            None => return false,
        };
        let null_defined = self.f.suffix.iter().any(|a| a == "null_pointer_is_valid");
        let Op::Call(c) = &mut self.f.inst_mut(i).op else {
            return false;
        };
        let before = c.attrs.args.clone();
        while c.attrs.args.len() < 2 {
            c.attrs.args.push(Default::default());
        }
        for attrs in &mut c.attrs.args[..2] {
            attrs.add(Attr::NoUndef);
            if !null_defined && attrs.get("nonnull").is_none() {
                attrs.add(Attr::Other("nonnull".into()));
            }
            let nonnull = attrs.get("nonnull").is_some();
            for want in [Some(1), bytes].into_iter().flatten() {
                let have = |kw: &str| {
                    attrs.get(kw).and_then(|a| match a {
                        Attr::Other(w) => w
                            .strip_prefix(kw)?
                            .strip_prefix('(')?
                            .strip_suffix(')')?
                            .parse::<u64>()
                            .ok(),
                        _ => None,
                    })
                };
                let or_null = if !null_defined || nonnull {
                    have("dereferenceable_or_null").unwrap_or(0)
                } else {
                    0
                };
                let want = core::cmp::max(want, or_null);
                if have("dereferenceable").unwrap_or(0) < want {
                    if !null_defined || nonnull {
                        attrs.0.retain(|a| !matches!(a, Attr::Other(w) if w.starts_with("dereferenceable_or_null(")));
                    }
                    attrs.add(Attr::Other(alloc::format!("dereferenceable({want})")));
                }
            }
        }
        c.attrs.args != before
    }

    fn len_width(&self, i: InstId) -> u32 {
        match self.f.inst(i).args[3].as_const().map(|c| &c.ty) {
            Some(Type::Int(w)) => *w,
            _ => 64,
        }
    }

    /// The `align` of the call's `k`th argument.
    fn param_align(&self, i: InstId, k: usize) -> Option<u64> {
        let Op::Call(c) = &self.f.inst(i).op else {
            return None;
        };
        c.attrs.args.get(k)?.0.iter().find_map(|a| match a {
            Attr::Align(x) => Some(*x),
            _ => None,
        })
    }

    fn set_param_align(&mut self, i: InstId, k: usize, align: u64) {
        let Op::Call(c) = &mut self.f.inst_mut(i).op else {
            return;
        };
        while c.attrs.args.len() <= k {
            c.attrs.args.push(Default::default());
        }
        c.attrs.args[k].add(Attr::Align(align));
    }

    /// Whether `v` points into a constant global (LLVM's `getModRefInfoMask` without mod).
    pub(super) fn constant_memory(&self, v: &Value) -> bool {
        match v {
            Value::Const(Constant {
                kind: ConstKind::Global(name),
                ..
            }) => self
                .module
                .globals
                .iter()
                .any(|g| g.name == *name && g.constant),
            _ => false,
        }
    }

    /// LLVM's `hasUndefSource`: `v` an `alloca` (through geps) used only here.
    fn undef_source(&self, v: &Value) -> bool {
        let mut v = v.clone();
        loop {
            let Value::Inst(d) = v else { return false };
            if self.users[d.0 as usize].len() != 1 {
                return false;
            }
            match &self.f.inst(d).op {
                Op::Gep { .. } => v = self.arg(d, 0),
                Op::Alloca { .. } => return true,
                _ => return false,
            }
        }
    }

    /// The alignment a pointer is known to have (LLVM's `getKnownAlignment`: its known
    /// trailing zero bits).
    fn known_align(&self, v: &Value, depth: u32) -> u64 {
        match v {
            Value::Arg(k) => self.f.params.get(*k as usize).and_then(|p| {
                p.attrs.0.iter().find_map(|a| match a {
                    Attr::Align(x) => Some(*x),
                    _ => None,
                })
            }),
            Value::Const(Constant {
                kind: ConstKind::Global(name),
                ..
            }) => self
                .module
                .globals
                .iter()
                .find(|g| g.name == *name)
                .and_then(|g| g.align),
            Value::Inst(d) => {
                let inst = self.f.inst(*d);
                match &inst.op {
                    Op::Alloca { elem, align, .. } => {
                        align.or_else(|| self.layout.align(elem).ok())
                    }
                    Op::Cast(CastOp::BitCast, _) if depth < MAX_DEPTH => {
                        Some(self.known_align(&inst.args[0], depth + 1))
                    }
                    Op::Gep { elem, .. } if depth < MAX_DEPTH => {
                        let base = self.known_align(&inst.args[0], depth + 1);
                        Some(core::cmp::min(
                            base,
                            self.gep_offset_align(elem, &inst.args[1..]),
                        ))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
        .map_or(1, |a| core::cmp::min(a, MAX_ALIGN))
    }

    /// The alignment of a gep's byte offset: of its constant part, and of each variable index
    /// times its stride.
    fn gep_offset_align(&self, elem: &Type, indices: &[Value]) -> u64 {
        let mut constant: u64 = 0;
        let mut align = MAX_ALIGN;
        let mut cur = elem.clone();
        for (k, idx) in indices.iter().enumerate() {
            let (stride, next) = if k == 0 {
                (self.layout.size(&cur).ok(), cur.clone())
            } else {
                match self.layout.shape(&cur) {
                    Ok(crate::codegen::Shape::Struct(fields, packed)) => {
                        let Some(f) = idx.as_int() else { return 1 };
                        let Some(off) = self
                            .layout
                            .offsets(&fields, packed)
                            .ok()
                            .and_then(|o| o.get(f as usize).copied())
                        else {
                            return 1;
                        };
                        constant = constant.wrapping_add(off);
                        cur = fields[f as usize].clone();
                        continue;
                    }
                    Ok(
                        crate::codegen::Shape::Array(_, e) | crate::codegen::Shape::Vector(_, e),
                    ) => (self.layout.size(&e).ok(), e),
                    _ => return 1,
                }
            };
            let Some(stride) = stride else { return 1 };
            match idx.as_int() {
                Some(c) => {
                    let w = match idx.as_const().map(|c| &c.ty) {
                        Some(Type::Int(w)) => *w,
                        _ => 64,
                    };
                    let c = crate::ir::sign_extend(c, w) as i64;
                    constant = constant.wrapping_add((c as u64).wrapping_mul(stride));
                }
                None => {
                    let tz = self.known(idx).trailing_zeros();
                    let a = low_bit(stride).checked_shl(tz).unwrap_or(MAX_ALIGN);
                    align = core::cmp::min(align, core::cmp::min(a, MAX_ALIGN));
                }
            }
            cur = next;
        }
        core::cmp::min(align, low_bit(constant))
    }
}
