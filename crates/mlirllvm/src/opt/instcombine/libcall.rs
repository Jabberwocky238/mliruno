//! Calls of the C library in `instcombine`: an allocation's size on its result
//! (`annotateAnyAllocSite`), and LLVM's `LibCallSimplifier`, the part of it there is: what
//! `printf`, `puts`, `strlen`, `strcmp`, `memcmp` read marked on their arguments (`noundef`,
//! `nonnull`, `dereferenceable`), and what of them folds to a constant or a byte loaded.
//!
//! Not (yet): the transformations that call a function the module may not declare (`printf` as
//! `puts` / `putchar`, `strcmp` as `memcmp`, `memcmp` as `bcmp`), `memcmp` of constants or as
//! one wide load, the fortified (`__*_chk`)
//! functions, the mathematical ones, `strlen` of a `select` or of an offset into a string.

use alloc::format;
use alloc::string::String;
use alloc::vec;

use super::super::fold;
use super::{Combiner, int_of};
use crate::ir::{
    Attr, BinOp, CastOp, ConstKind, Constant, Flags, InstId, Op, ParamAttrs, Tail, Type, Value,
};

/// The library functions known, with their prototypes: the parameters and the result
/// (`isValidProtoForLibFunc`); `S` is `size_t`, `P` a pointer, `I` an `int`.
const KNOWN: &[(&str, &str, char, bool)] = &[
    ("printf", "P", 'I', true),
    ("puts", "P", 'I', false),
    ("strlen", "P", 'S', false),
    ("strcmp", "PP", 'I', false),
    ("memcmp", "PPS", 'I', false),
];

impl Combiner<'_> {
    /// The library function `i` calls, if a known one with its prototype, and the call one the
    /// library's function may be simplified in (not `nobuiltin`, `musttail`, `notail`).
    fn library(&self, i: InstId) -> Option<&'static str> {
        let inst = self.f.inst(i);
        let Op::Call(c) = &inst.op else {
            return None;
        };
        let Value::Const(Constant {
            kind: ConstKind::Global(name),
            ..
        }) = &inst.args[0]
        else {
            return None;
        };
        let &(lib, params, ret, vararg) = KNOWN.iter().find(|k| k.0 == name)?;
        if !c.cc.is_empty()
            || matches!(c.tail, Tail::MustTail | Tail::NoTail)
            || c.attrs.func.iter().any(|a| a == "nobuiltin")
            || self
                .f
                .suffix
                .iter()
                .any(|a| a == "\"no-builtins\"" || *a == format!("\"no-builtin-{name}\""))
        {
            return None;
        }
        let Type::Function(ft) = &c.fty else {
            return None;
        };
        let size = Type::Int(self.layout.ptr_bytes as u32 * 8);
        let fits = |t: &Type, k: char| match k {
            'P' => t.is_ptr(),
            'S' => *t == size,
            _ => *t == Type::Int(32),
        };
        let ok = ft.vararg == vararg
            && ft.params.len() == params.len()
            && ft
                .params
                .iter()
                .zip(params.chars())
                .all(|(t, k)| fits(t, k))
            && fits(&ft.ret, ret);
        ok.then_some(lib)
    }

    /// The parameter attributes of argument `k` of the call `i`.
    fn param_attrs(&mut self, i: InstId, k: usize) -> &mut ParamAttrs {
        let Op::Call(c) = &mut self.f.inst_mut(i).op else {
            unreachable!("a call")
        };
        while c.attrs.args.len() <= k {
            c.attrs.args.push(Default::default());
        }
        &mut c.attrs.args[k]
    }

    /// The bytes of `dereferenceable(n)` / `dereferenceable_or_null(n)` of argument `k`.
    fn param_bytes(&mut self, i: InstId, k: usize, keyword: &str) -> u64 {
        match self.param_attrs(i, k).get(keyword) {
            Some(Attr::Other(w)) => bytes_of(w),
            _ => 0,
        }
    }

    /// LLVM's `NullPointerIsDefined` of argument `k` of `i`.
    fn null_defined_at(&self, i: InstId, k: usize) -> bool {
        !matches!(self.f.value_type(&self.arg(i, k + 1)), Type::Ptr(0))
            || self.f.suffix.iter().any(|a| a == "null_pointer_is_valid")
    }

    /// LLVM's `annotateDereferenceableBytes`.
    fn annotate_bytes(&mut self, i: InstId, k: usize, n: u64) {
        let defined = self.null_defined_at(i, k);
        let nonnull = self.param_has(i, k, "nonnull");
        let mut bytes = n;
        if !defined || nonnull {
            bytes = bytes.max(self.param_bytes(i, k, "dereferenceable_or_null"));
        }
        if self.param_bytes(i, k, "dereferenceable") < bytes {
            let a = self.param_attrs(i, k);
            if !defined || nonnull {
                a.0.retain(
                    |x| !matches!(x, Attr::Other(w) if w.starts_with("dereferenceable_or_null(")),
                );
            }
            a.add(Attr::Other(format!("dereferenceable({bytes})")));
        }
    }

    /// LLVM's `annotateNonNullNoUndefBasedOnAccess`.
    fn annotate_access(&mut self, i: InstId, k: usize) {
        if !self.param_has(i, k, "noundef") {
            self.param_attrs(i, k).add(Attr::NoUndef);
        }
        if !self.param_has(i, k, "nonnull") {
            if self.null_defined_at(i, k) {
                return;
            }
            self.param_attrs(i, k)
                .add(Attr::Other(String::from("nonnull")));
        }
        self.annotate_bytes(i, k, 1);
    }

    /// The arguments an allocation's size is (`allocsize`): as written on the call or the
    /// declaration, or, as attribute groups are not kept, the C library's allocation functions
    /// as clang declares them.
    fn alloc_size_args(&self, i: InstId) -> Option<(usize, Option<usize>)> {
        let inst = self.f.inst(i);
        let Op::Call(c) = &inst.op else {
            return None;
        };
        let Value::Const(Constant {
            kind: ConstKind::Global(name),
            ..
        }) = &inst.args[0]
        else {
            return None;
        };
        if name.starts_with("llvm.") || c.attrs.func.iter().any(|a| a == "nobuiltin") {
            return None;
        }
        let decl = self.module.functions.iter().find(|g| g.name == *name);
        let written = c
            .attrs
            .func
            .iter()
            .chain(decl.into_iter().flat_map(|g| g.suffix.iter()))
            .find_map(|a| a.strip_prefix("allocsize(")?.strip_suffix(')'));
        if let Some(w) = written {
            let mut k = w.split(',').map(|x| x.trim().parse::<usize>().ok());
            return Some((k.next()??, k.next().flatten()));
        }
        let Type::Function(ft) = &c.fty else {
            return None;
        };
        if !ft.ret.is_ptr() {
            return None;
        }
        let size = Type::Int(self.layout.ptr_bytes as u32 * 8);
        let (args, at) = match name.as_str() {
            "malloc" | "valloc" => (alloc::vec![size.clone()], (0, None)),
            "calloc" => (alloc::vec![size.clone(), size.clone()], (0, Some(1))),
            "realloc" | "reallocf" => (alloc::vec![Type::Ptr(0), size.clone()], (1, None)),
            "aligned_alloc" => (alloc::vec![size.clone(), size.clone()], (1, None)),
            _ => return None,
        };
        (ft.params == args && !ft.vararg).then_some(at)
    }

    /// LLVM's `annotateAnyAllocSite`: the size allocated, when constant, as
    /// `dereferenceable_or_null` of the result (`dereferenceable` if `nonnull`); the alignment
    /// argument (`allocalign`), when a constant power of two, as `align`.
    pub(super) fn alloc_site(&mut self, i: InstId) -> bool {
        if !self.f.inst(i).ty.is_ptr() {
            return false;
        }
        let constant = |s: &Self, k: usize| int_of(s.f.inst(i).args.get(k + 1)?).map(|(_, v)| v);
        let bytes = self.alloc_size_args(i).and_then(|(a, b)| {
            let x = constant(self, a)?;
            match b {
                Some(b) => x.checked_mul(constant(self, b)?).filter(|v| *v < 1 << 64),
                None => Some(x),
            }
        });
        let decl = match &self.f.inst(i).args[0] {
            Value::Const(Constant {
                kind: ConstKind::Global(n),
                ..
            }) => self.module.functions.iter().find(|g| g.name == *n),
            _ => None,
        };
        let callee_nonnull = decl.is_some_and(|g| g.ret_attrs.get("nonnull").is_some());
        let Op::Call(c) = &self.f.inst(i).op else {
            return false;
        };
        // getAllocAlignment: the argument marked `allocalign`
        let align_arg = (0..self.f.inst(i).args.len() - 1).find(|&k| {
            c.attrs
                .args
                .get(k)
                .is_some_and(|a| a.get("allocalign").is_some())
                || decl.is_some_and(|g| {
                    g.params
                        .get(k)
                        .is_some_and(|p| p.attrs.get("allocalign").is_some())
                })
        });
        let align = align_arg
            .and_then(|k| constant(self, k))
            .filter(|a| a.is_power_of_two() && *a < 1 << 32);
        let Op::Call(c) = &mut self.f.inst_mut(i).op else {
            return false;
        };
        let mut changed = false;
        if let Some(n) = bytes.filter(|n| *n != 0) {
            let ret = &mut c.attrs.ret;
            let keyword = if ret.get("nonnull").is_some() || callee_nonnull {
                "dereferenceable"
            } else {
                "dereferenceable_or_null"
            };
            changed = ret.get(keyword).is_none();
            ret.add(Attr::Other(format!("{keyword}({n})")));
        }
        if let Some(a) = align {
            let a = a as u64;
            if c.attrs.ret.align().unwrap_or(1) < a {
                c.attrs.ret.add(Attr::Align(a));
                changed = true;
            }
        }
        changed
    }

    /// LLVM's `LibCallSimplifier::optimizeCall` of a library function: the call's value, or
    /// `None`; the arguments marked in passing.
    pub(super) fn libcall(&mut self, i: InstId) -> Option<Value> {
        // the memory intrinsics: their arguments marked (optimizeMemSet / MemCpy / MemMove)
        if let Some(ks) = self.mem_intrinsic(i) {
            let size = self.arg(i, 3);
            self.annotate_sized(i, ks, &size);
            return None;
        }
        let lib = self.library(i)?;
        match lib {
            "printf" => {
                // optimizePrintFString, the part of it that calls nothing new
                if let Some(s) = self.string(&self.arg(i, 1))
                    && s.is_empty()
                {
                    return Some(Value::Const(Constant::int(32, 0)));
                }
                self.annotate_access(i, 0);
                None
            }
            "puts" => {
                self.annotate_access(i, 0);
                None
            }
            "strlen" => {
                if let Some(s) = self.string(&self.arg(i, 1)) {
                    let w = self.layout.ptr_bytes as u32 * 8;
                    return Some(Value::Const(Constant::int(w, s.len() as u128)));
                }
                self.annotate_access(i, 0);
                None
            }
            "strcmp" => self.strcmp(i),
            "memcmp" => self.memcmp(i),
            _ => None,
        }
    }

    /// The pointer arguments of `llvm.memset` / `llvm.memcpy` / `llvm.memmove` called by `i`,
    /// a call they may be simplified in.
    fn mem_intrinsic(&self, i: InstId) -> Option<&'static [usize]> {
        let inst = self.f.inst(i);
        let Op::Call(c) = &inst.op else {
            return None;
        };
        let Value::Const(Constant {
            kind: ConstKind::Global(name),
            ..
        }) = &inst.args[0]
        else {
            return None;
        };
        if !c.cc.is_empty()
            || matches!(c.tail, Tail::MustTail | Tail::NoTail)
            || c.attrs.func.iter().any(|a| a == "nobuiltin")
        {
            return None;
        }
        if name.starts_with("llvm.memset.p") {
            Some(&[0])
        } else if name.starts_with("llvm.memcpy.p") || name.starts_with("llvm.memmove.p") {
            Some(&[0, 1])
        } else {
            None
        }
    }

    /// LLVM's `annotateNonNullAndDereferenceable` of arguments `ks` accessed for `size` bytes.
    fn annotate_sized(&mut self, i: InstId, ks: &[usize], size: &Value) {
        if let Some((_, n)) = int_of(size) {
            for &k in ks {
                self.annotate_access(i, k);
            }
            for &k in ks {
                self.annotate_bytes(i, k, u64::try_from(n).unwrap_or(u64::MAX));
            }
        } else if self.known(size).one != 0 {
            for &k in ks {
                self.annotate_access(i, k);
            }
            if let Some(d) = size.as_inst()
                && matches!(self.f.inst(d).op, Op::Select(_))
                && let (Some((_, x)), Some((_, y))) = (int_of(&self.arg(d, 1)), int_of(&self.arg(d, 2)))
            {
                for &k in ks {
                    self.annotate_bytes(i, k, u64::try_from(x.min(y)).unwrap_or(u64::MAX));
                }
            }
        }
    }

    /// The constant string `v` points at (LLVM's `getConstantStringInfo`).
    fn string(&self, v: &Value) -> Option<alloc::vec::Vec<u8>> {
        fold::string(self.module, self.layout, v.as_const()?)
    }

    /// LLVM's `optimizeStrCmp`.
    fn strcmp(&mut self, i: InstId) -> Option<Value> {
        let (p1, p2) = (self.arg(i, 1), self.arg(i, 2));
        if p1 == p2 {
            return Some(Value::Const(Constant::int(32, 0)));
        }
        let (s1, s2) = (self.string(&p1), self.string(&p2));
        if let (Some(a), Some(b)) = (&s1, &s2) {
            let r = match a.cmp(b) {
                core::cmp::Ordering::Less => u128::from(u32::MAX),
                core::cmp::Ordering::Equal => 0,
                core::cmp::Ordering::Greater => 1,
            };
            return Some(Value::Const(Constant::int(32, r)));
        }
        let first_byte = |s: &mut Self, p: Value| {
            let load = s.build(
                Op::Load {
                    align: Some(1),
                    volatile: false,
                    atomic: None,
                },
                Type::Int(8),
                vec![p],
                "strcmpload",
            );
            s.build(
                Op::Cast(CastOp::ZExt, Flags::default()),
                Type::Int(32),
                vec![load],
                "",
            )
        };
        if s1.as_ref().is_some_and(|s| s.is_empty()) {
            let z = first_byte(self, p2);
            return Some(self.build(
                Op::Bin(BinOp::Sub, Flags::default()),
                Type::Int(32),
                vec![Value::Const(Constant::int(32, 0)), z],
                "",
            ));
        }
        if s2.as_ref().is_some_and(|s| s.is_empty()) {
            return Some(first_byte(self, p1));
        }
        // GetStringLength: with the NUL
        if let Some(s) = &s1 {
            self.annotate_bytes(i, 0, s.len() as u64 + 1);
        }
        if let Some(s) = &s2 {
            self.annotate_bytes(i, 1, s.len() as u64 + 1);
        }
        self.annotate_access(i, 0);
        self.annotate_access(i, 1);
        None
    }

    /// LLVM's `optimizeMemCmp`, the part of `optimizeMemCmpBCmpCommon` there is.
    fn memcmp(&mut self, i: InstId) -> Option<Value> {
        let (l, r) = (self.arg(i, 1), self.arg(i, 2));
        let size = self.arg(i, 3);
        self.annotate_sized(i, &[0, 1], &size);
        if l == r {
            return Some(Value::Const(Constant::int(32, 0)));
        }
        let (_, n) = int_of(&size)?;
        if n == 0 {
            return Some(Value::Const(Constant::int(32, 0)));
        }
        // optimizeMemCmpConstantSize: one byte
        if n == 1 {
            let byte = |s: &mut Self, p: Value, load: &str, ext: &str| {
                let v = s.build(
                    Op::Load {
                        align: Some(1),
                        volatile: false,
                        atomic: None,
                    },
                    Type::Int(8),
                    vec![p],
                    load,
                );
                s.build(
                    Op::Cast(CastOp::ZExt, Flags::default()),
                    Type::Int(32),
                    vec![v],
                    ext,
                )
            };
            let a = byte(self, l, "lhsc", "lhsv");
            let b = byte(self, r, "rhsc", "rhsv");
            return Some(self.build(
                Op::Bin(BinOp::Sub, Flags::default()),
                Type::Int(32),
                vec![a, b],
                "chardiff",
            ));
        }
        None
    }
}

/// `n` of `dereferenceable(n)`.
fn bytes_of(w: &str) -> u64 {
    w.split_once('(')
        .and_then(|(_, r)| r.strip_suffix(')'))
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}
