//! Calls of the C library in `instcombine`: an allocation's size on its result
//! (`annotateAnyAllocSite`), and LLVM's `LibCallSimplifier`, the part of it there is: what
//! `printf`, `puts`, `strlen`, `strcmp`, `memcmp`, `strcpy`, `snprintf` read marked on their
//! arguments (`noundef`, `nonnull`, `dereferenceable`), what of them folds to a constant or a
//! byte loaded, `strcmp` of a constant string as `memcmp`, `strcpy` of one as `llvm.memcpy`,
//! and the fortified `__strcpy_chk` / `__snprintf_chk` as the plain functions when the object
//! is known big enough (the functions called anew declared, as LLVM's `getOrInsertLibFunc`).
//!
//! `printf` of a plain format as `puts` / `putchar` (a new string global made, as
//! `CreateGlobalString`), `puts("")` as `putchar('\n')`.
//!
//! Not (yet): `memcmp` as `bcmp`, `memcmp` of constants or as
//! one wide load, the other fortified functions, `snprintf` of a format of no conversion or of
//! `%c` / `%s` alone, the mathematical functions, `strlen` of a `select` or of an offset into
//! a string.

use alloc::format;
use alloc::string::String;
use alloc::vec;

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::super::{basicaa, fold};
use super::{Combiner, int_of, ones};
use crate::ir::{
    Attr, BinOp, Call, CastOp, ConstKind, Constant, Flags, FunctionType, IPred, InstId, Op, ParamAttrs,
    Tail, Type, Value,
};

/// The library functions known, with their prototypes: the parameters and the result
/// (`isValidProtoForLibFunc`); `S` is `size_t`, `P` a pointer, `I` an `int`, `L` a `long` (as
/// wide as a pointer), `Q` a `long long`, `D` a `double`, `F` a `float`.
const KNOWN: &[(&str, &str, char, bool)] = &[
    ("printf", "P", 'I', true),
    ("puts", "P", 'I', false),
    ("strlen", "P", 'S', false),
    ("strcmp", "PP", 'I', false),
    ("memcmp", "PPS", 'I', false),
    ("bcmp", "PPS", 'I', false),
    ("strcpy", "PP", 'P', false),
    ("strcat", "PP", 'P', false),
    ("snprintf", "PSP", 'I', true),
    ("__strcpy_chk", "PPS", 'P', false),
    ("__snprintf_chk", "PSISP", 'I', true),
    ("log", "D", 'D', false),
    ("logf", "F", 'F', false),
    ("log2", "D", 'D', false),
    ("log2f", "F", 'F', false),
    ("log10", "D", 'D', false),
    ("log10f", "F", 'F', false),
    ("pow", "DD", 'D', false),
    ("sqrt", "D", 'D', false),
    ("abs", "I", 'I', false),
    ("labs", "L", 'L', false),
    ("llabs", "Q", 'Q', false),
    ("powf", "FF", 'F', false),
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
            'L' => *t == size,
            'Q' => *t == Type::Int(64),
            'D' => *t == Type::Float(crate::ir::FloatKind::Double),
            'F' => *t == Type::Float(crate::ir::FloatKind::Float),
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
    /// declaration, or in their attribute groups (as LLVM 23, not by the C library's names: a
    /// `malloc` declared without it is not one).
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
        let grouped = |gs: &[alloc::string::String]| {
            gs.iter().flat_map(|g| self.module.attr_groups.get(g).into_iter().flatten()).cloned().collect::<Vec<_>>()
        };
        let mut attrs: Vec<alloc::string::String> = c.attrs.func.clone();
        attrs.extend(grouped(&c.attrs.groups));
        if let Some(g) = decl {
            attrs.extend(g.suffix.iter().cloned());
            attrs.extend(grouped(&g.groups));
        }
        let w = attrs.iter().find_map(|a| a.strip_prefix("allocsize(")?.strip_suffix(')'))?;
        let mut k = w.split(',').map(|x| x.trim().parse::<usize>().ok());
        Some((k.next()??, k.next().flatten()))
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
        let (Op::Call(c) | Op::Invoke { call: c, .. }) = &self.f.inst(i).op else {
            return false;
        };
        // getAllocAlignment: the argument marked `allocalign`
        let align_arg = (0..self.f.inst(i).call_args().len()).find(|&k| {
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
        let (Op::Call(c) | Op::Invoke { call: c, .. }) = &mut self.f.inst_mut(i).op else {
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
                if let Some(v) = self.printf_string(i) {
                    return Some(v);
                }
                self.annotate_access(i, 0);
                None
            }
            "puts" => {
                // optimizePuts: puts("") as putchar('\n')
                self.annotate_access(i, 0);
                if self.users[i.0 as usize].is_empty()
                    && self.string(&self.arg(i, 1)).is_some_and(|s| s.is_empty())
                {
                    let ty = self.f.inst(i).ty.clone();
                    return Some(self.put_char(i, Value::Const(Constant::int(ty.int_bits()?, u128::from(b'\n')))));
                }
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
            "memcmp" => self.memcmp(i).or_else(|| self.memcmp_bcmp(i)),
            "bcmp" => self.memcmp(i),
            "strcpy" => self.strcpy(i),
            "strcat" => self.strcat(i),
            "snprintf" => self.snprintf(i),
            "__strcpy_chk" => self.strcpy_chk(i),
            "__snprintf_chk" => self.snprintf_chk(i),
            "log" | "logf" | "log2" | "log2f" | "log10" | "log10f" => self.log(i, lib),
            "pow" | "powf" => self.pow(i),
            "sqrt" => self.sqrt(i),
            "abs" | "labs" | "llabs" => self.abs_call(i),
            _ => None,
        }
    }

    /// LLVM's `optimizePrintFString`: `printf` of a format of no conversion as nothing, as
    /// `putchar` of its one character, or as `puts` of it without its last `\n` (the result
    /// unused), and of `%s`, `%c` or `%s\n` alone likewise.
    fn printf_string(&mut self, i: InstId) -> Option<Value> {
        let format = self.string(&self.arg(i, 1))?;
        let ty = self.f.inst(i).ty.clone();
        if format.is_empty() {
            // the call goes; its value, if used, is 0
            return Some(Value::Const(Constant::int(ty.int_bits().unwrap_or(32), 0)));
        }
        if !self.users[i.0 as usize].is_empty() {
            return None;
        }
        let w = ty.int_bits()?;
        let char_of = |c: u8| Value::Const(Constant::int(w, u128::from(c)));
        let n = self.f.inst(i).call_args().len();
        // isLibFuncEmittable: no other global of the name (else the fold gives up)
        let i32t = Type::Int(32);
        let can_char = self.emittable("putchar", &function(i32t.clone(), vec![i32t.clone()], false));
        let can_s = self.emittable("puts", &function(i32t, vec![Type::Ptr(0)], false));
        if format.len() == 1 || format == b"%%" {
            return can_char.then(|| self.put_char(i, char_of(format[0])));
        }
        if format == b"%s" && n > 1 {
            let s = self.string(&self.arg(i, 2))?;
            if s.is_empty() {
                return Some(Value::Inst(i));
            }
            if s.len() == 1 {
                return can_char.then(|| self.put_char(i, char_of(s[0])));
            }
            if s.last() == Some(&b'\n') {
                if !can_s {
                    return None;
                }
                let g = self.cx.global_string(&s[..s.len() - 1]);
                return Some(self.put_s(i, Value::Const(Constant::global(g))));
            }
            return None;
        }
        if format.last() == Some(&b'\n') && !format.contains(&b'%') {
            if !can_s {
                return None;
            }
            let g = self.cx.global_string(&format[..format.len() - 1]);
            return Some(self.put_s(i, Value::Const(Constant::global(g))));
        }
        if format == b"%c" && n > 1 && let Type::Int(aw) = self.f.value_type(&self.arg(i, 2)) {
            let c = self.arg(i, 2);
            let v = match aw.cmp(&w) {
                core::cmp::Ordering::Equal => c,
                core::cmp::Ordering::Less => self.build_cast(CastOp::ZExt, Flags::default(), c, &ty),
                core::cmp::Ordering::Greater => self.build_cast(CastOp::Trunc, Flags::default(), c, &ty),
            };
            return can_char.then(|| self.put_char(i, v));
        }
        if format == b"%s\n" && n > 1 && self.f.value_type(&self.arg(i, 2)).is_ptr() {
            let p = self.arg(i, 2);
            return can_s.then(|| self.put_s(i, p));
        }
        None
    }

    /// LLVM's `emitPutChar` in place of call `i` (its tail kind kept, `copyFlags`).
    fn put_char(&mut self, i: InstId, c: Value) -> Value {
        let ty = Type::Int(32);
        let fty = function(ty.clone(), vec![ty], false);
        self.emit_call(i, "putchar", fty, vec![c])
    }

    /// LLVM's `emitPutS` in place of call `i` (its tail kind kept, `copyFlags`).
    fn put_s(&mut self, i: InstId, s: Value) -> Value {
        let fty = function(Type::Int(32), vec![Type::Ptr(0)], false);
        self.emit_call(i, "puts", fty, vec![s])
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
        let (n1, n2) = (s1.map(|s| s.len() as u64 + 1), s2.map(|s| s.len() as u64 + 1));
        if let Some(n) = n1 {
            self.annotate_bytes(i, 0, n);
        }
        if let Some(n) = n2 {
            self.annotate_bytes(i, 1, n);
        }
        // memcmp of the constant string's bytes, and its NUL
        let n = match (n1, n2) {
            (None, Some(n)) if self.memcmp_of(i, &p1, n) => Some(n),
            (Some(n), None) if self.memcmp_of(i, &p2, n) => Some(n),
            _ => None,
        };
        if let Some(n) = n {
            let w = self.layout.ptr_bytes as u32 * 8;
            let fty = function(Type::Int(32), vec![Type::Ptr(0), Type::Ptr(0), Type::Int(w)], false);
            let size = Value::Const(Constant::int(w, u128::from(n)));
            return Some(self.emit_call(i, "memcmp", fty, vec![p1, p2, size]));
        }
        self.annotate_access(i, 0);
        self.annotate_access(i, 1);
        None
    }

    /// LLVM's `canTransformToMemCmp`: whether `strcmp` call `i`, of a constant string of `n`
    /// bytes and `p`, may be `memcmp` of `n` bytes: only compared with zero, `p` known to have
    /// the bytes.
    fn memcmp_of(&self, i: InstId, p: &Value, n: u64) -> bool {
        self.users_of(i).iter().all(|&u| {
            let inst = self.f.inst(u);
            matches!(inst.op, Op::ICmp(..)) && int_of(&inst.args[1]).is_some_and(|(_, v)| v == 0)
        }) && basicaa::dereferenceable(self.f, self.module, self.layout, p, n, 1)
            && !self.module.fn_has(self.f, "sanitize_memory")
    }

    /// Whether the library function `name` of type `fty` may be called (LLVM's
    /// `isLibFuncEmittable`): the module has no global of its name but a function of that type.
    pub(super) fn emittable(&self, name: &str, fty: &Type) -> bool {
        if self.module.global(name).is_some() {
            return false;
        }
        match self.module.function(name) {
            Some(g) => {
                let Type::Function(ft) = fty else { return false };
                g.ret == ft.ret && g.vararg == ft.vararg && g.params.iter().map(|p| &p.ty).eq(ft.params.iter())
            }
            None => true,
        }
    }

    /// A call of the library function or intrinsic `name`, of type `fty`, before the call `i`,
    /// the function declared (LLVM's `emitLibCall`): named after it, `tail` as `i` is
    /// (`copyFlags`).
    pub(super) fn emit_call(&mut self, i: InstId, name: &str, fty: Type, args: Vec<Value>) -> Value {
        self.emit_call_named(i, name, fty, args, name)
    }

    /// [`Combiner::emit_call`], the call named `value` (if not empty and not `void`).
    pub(super) fn emit_call_named(&mut self, i: InstId, name: &str, fty: Type, args: Vec<Value>, value: &str) -> Value {
        self.declare(name, &fty);
        let Type::Function(ft) = &fty else {
            unreachable!("a function type")
        };
        let ret = ft.ret.clone();
        let tail = match &self.f.inst(i).op {
            Op::Call(c) => c.tail,
            _ => Tail::None,
        };
        let mut all = vec![Value::Const(Constant::global(String::from(name)))];
        all.extend(args);
        let named = if ret == Type::Void { "" } else { value };
        self.build(Op::Call(Call { fty, tail, ..Call::default() }), ret, all, named)
    }

    /// LLVM's `isFortifiedCallFoldable` of call `i`: whether the checks of argument `obj`, the
    /// size of the object, are not needed, with the arguments `size` (the bytes written),
    /// `string` (the string copied) and `flag` (which must be 0).
    fn fortified_foldable(
        &mut self,
        i: InstId,
        obj: usize,
        size: Option<usize>,
        string: Option<usize>,
        flag: Option<usize>,
    ) -> bool {
        if let Some(k) = flag
            && int_of(&self.arg(i, k + 1)).is_none_or(|(_, v)| v != 0)
        {
            return false;
        }
        if let Some(k) = size
            && self.arg(i, obj + 1) == self.arg(i, k + 1)
        {
            return true;
        }
        let Some((w, o)) = int_of(&self.arg(i, obj + 1)) else {
            return false;
        };
        if o == ones(w) {
            return true;
        }
        if let Some(k) = string {
            let Some(s) = self.string(&self.arg(i, k + 1)) else {
                return false;
            };
            let n = s.len() as u64 + 1;
            self.annotate_bytes(i, k, n);
            return o >= u128::from(n);
        }
        if let Some(k) = size
            && let Some((_, n)) = int_of(&self.arg(i, k + 1))
        {
            return o >= n;
        }
        false
    }

    /// LLVM's `optimizeStrpCpyChk` of `__strcpy_chk`: `strcpy` when the string fits, that
    /// simplified at once; `__memcpy_chk` of a constant string that may not.
    fn strcpy_chk(&mut self, i: InstId) -> Option<Value> {
        if !self.fortified_foldable(i, 2, None, Some(1), None) {
            // `__memcpy_chk` of the string and its NUL
            let n = self.string(&self.arg(i, 2))?.len() as u64 + 1;
            self.annotate_bytes(i, 1, n);
            let w = self.layout.ptr_bytes as u32 * 8;
            let fty = function(Type::Ptr(0), vec![Type::Ptr(0), Type::Ptr(0), Type::Int(w), Type::Int(w)], false);
            let args = vec![self.arg(i, 1), self.arg(i, 2), Value::Const(Constant::int(w, u128::from(n))), self.arg(i, 3)];
            return Some(self.emit_call_named(i, "__memcpy_chk", fty, args, ""));
        }
        let fty = function(Type::Ptr(0), vec![Type::Ptr(0), Type::Ptr(0)], false);
        let args = vec![self.arg(i, 1), self.arg(i, 2)];
        let call = self.emit_call(i, "strcpy", fty, args);
        let c = call.as_inst()?;
        match self.strcpy(c) {
            Some(v) => {
                self.erase(c);
                Some(v)
            }
            None => Some(call),
        }
    }

    /// LLVM's `optimizeStrCpy`: of a constant string, `llvm.memcpy` of it and its NUL.
    fn strcpy(&mut self, i: InstId) -> Option<Value> {
        let (dst, src) = (self.arg(i, 1), self.arg(i, 2));
        if dst == src {
            return Some(src);
        }
        self.annotate_access(i, 0);
        self.annotate_access(i, 1);
        let n = self.string(&src)?.len() as u64 + 1;
        self.annotate_bytes(i, 1, n);
        let w = self.layout.ptr_bytes as u32 * 8;
        let (pd, ps) = (self.f.value_type(&dst), self.f.value_type(&src));
        let (Type::Ptr(ad), Type::Ptr(as_)) = (&pd, &ps) else {
            return None;
        };
        let name = format!("llvm.memcpy.p{ad}.p{as_}.i{w}");
        let fty = function(Type::Void, vec![pd.clone(), ps.clone(), Type::Int(w), Type::Int(1)], false);
        let size = Value::Const(Constant::int(w, u128::from(n)));
        let args = vec![dst.clone(), src, size, Value::Const(Constant::int(1, 0))];
        let m = self.emit_call(i, &name, fty, args).as_inst()?;
        // mergeAttributesAndFlags: the call's attributes, the ones of a result dropped
        let Op::Call(old) = &self.f.inst(i).op else {
            return None;
        };
        let mut attrs = old.attrs.clone();
        attrs.ret = ParamAttrs::default();
        attrs.args.resize(2, ParamAttrs::default());
        for a in &mut attrs.args {
            if a.align().is_none() {
                a.add(Attr::Align(1));
            }
        }
        if let Op::Call(c) = &mut self.f.inst_mut(m).op {
            c.attrs = attrs;
        }
        Some(dst)
    }

    /// LLVM's `optimizeStrCat`: `strcat(x, s)` of a constant string `s` as
    /// `memcpy(x + strlen(x), s, |s| + 1)` (`emitStrLenMemCpy`); of `""` as `x`.
    fn strcat(&mut self, i: InstId) -> Option<Value> {
        let (dst, src) = (self.arg(i, 1), self.arg(i, 2));
        self.annotate_access(i, 0);
        self.annotate_access(i, 1);
        let len = self.string(&src)?.len() as u64;
        self.annotate_bytes(i, 1, len + 1);
        if len == 0 {
            return Some(dst);
        }
        let w = self.layout.ptr_bytes as u32 * 8;
        let (pd, ps) = (self.f.value_type(&dst), self.f.value_type(&src));
        let (Type::Ptr(ad), Type::Ptr(as_)) = (&pd, &ps) else {
            return None;
        };
        self.at = i;
        let strlen = self.emit_call(i, "strlen", function(Type::Int(w), vec![pd.clone()], false), vec![dst.clone()]);
        let flags = crate::ir::GepFlags { inbounds: true, ..Default::default() };
        let end = self.build(Op::Gep { elem: Type::Int(8), flags }, pd.clone(), vec![dst.clone(), strlen], "endptr");
        let name = format!("llvm.memcpy.p{ad}.p{as_}.i{w}");
        let fty = function(Type::Void, vec![pd, ps, Type::Int(w), Type::Int(1)], false);
        let size = Value::Const(Constant::int(w, u128::from(len + 1)));
        let args = vec![end, src, size, Value::Const(Constant::int(1, 0))];
        let m = self.emit_call(i, &name, fty, args).as_inst()?;
        if let Op::Call(c) = &mut self.f.inst_mut(m).op {
            c.attrs.args = vec![ParamAttrs::default(); 2];
            for a in &mut c.attrs.args {
                a.add(Attr::Align(1));
            }
        }
        Some(dst)
    }

    /// LLVM's `optimizeSNPrintfChk`: `snprintf` when the size fits.
    fn snprintf_chk(&mut self, i: InstId) -> Option<Value> {
        if !self.fortified_foldable(i, 3, Some(1), None, Some(2)) {
            return None;
        }
        let args = self.f.inst(i).args.clone();
        let size = self.f.value_type(&args[2]);
        let fty = function(Type::Int(32), vec![Type::Ptr(0), size, Type::Ptr(0)], true);
        let mut new = vec![args[1].clone(), args[2].clone(), args[5].clone()];
        new.extend(args[6..].iter().cloned());
        Some(self.emit_call(i, "snprintf", fty, new))
    }

    /// LLVM's `optimizeSnPrintF`, the destination marked when the size is not zero. Not (yet):
    /// what `optimizeSnPrintFString` makes of a format of no conversion, or of `%c` / `%s` of a
    /// constant string alone: such a call is left as it is.
    fn snprintf(&mut self, i: InstId) -> Option<Value> {
        let n = self.f.inst(i).call_args().len();
        if let Some((_, size)) = int_of(&self.arg(i, 2))
            && size <= i32::MAX as u128
            && let Some(fmt) = self.string(&self.arg(i, 3))
        {
            let unported = match (n, fmt.as_slice()) {
                (3, f) => !f.contains(&b'%'),
                (4, b"%c") => true,
                (4, b"%s") => self.string(&self.arg(i, 4)).is_some(),
                _ => false,
            };
            if unported {
                return None;
            }
        }
        let size = self.arg(i, 2);
        if int_of(&size).is_some_and(|(_, v)| v != 0) || self.known(&size).one != 0 {
            self.annotate_access(i, 0);
        }
        None
    }

    /// `optimizeMemCmp`'s `memcmp(x, y, n) == 0` as `bcmp(x, y, n) == 0`, where the C library
    /// has `bcmp` (LLVM's `hasBcmp`).
    fn memcmp_bcmp(&mut self, i: InstId) -> Option<Value> {
        let triple = self.module.triple.as_deref()?;
        let mut parts = triple.split('-').skip(2);
        let (os, env) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        let has = if os.starts_with("linux") {
            env.starts_with("gnu") || env.starts_with("musl")
        } else {
            os.starts_with("freebsd") || os.starts_with("solaris")
        };
        // isOnlyUsedInZeroEqualityComparison
        let users = self.users_of(i);
        if !has
            || users.is_empty()
            || !users.iter().all(|&u| {
                matches!(self.f.inst(u).op, Op::ICmp(IPred::Eq | IPred::Ne, _)) && int_of(&self.arg(u, 1)).is_some_and(|(_, z)| z == 0)
            })
        {
            return None;
        }
        let w = self.layout.ptr_bytes as u32 * 8;
        let fty = function(Type::Int(32), vec![Type::Ptr(0), Type::Ptr(0), Type::Int(w)], false);
        let args = vec![self.arg(i, 1), self.arg(i, 2), self.arg(i, 3)];
        self.at = i;
        Some(self.emit_call(i, "bcmp", fty, args))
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

/// The function type of `params` to `ret`.
fn function(ret: Type, params: Vec<Type>, vararg: bool) -> Type {
    Type::Function(Box::new(FunctionType { ret, params, vararg }))
}

/// `n` of `dereferenceable(n)`.
fn bytes_of(w: &str) -> u64 {
    w.split_once('(')
        .and_then(|(_, r)| r.strip_suffix(')'))
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn printf_as_puts_and_putchar() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/printf.ll"), include_str!("../../../tests/opt/instcombine/printf.expected.ll"));
    }

    #[test]
    fn new_strings_aligned_as_i8_preferred() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/printfalign.ll"), include_str!("../../../tests/opt/instcombine/printfalign.expected.ll"));
    }
}
