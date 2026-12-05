//! Intrinsics (LLVM's `Intrinsics.td`, `AutoUpgrade`, `IntrinsicLowering`): one [`Intrinsic`] per
//! LLVM intrinsic ID, one file each, held by name in an [`Intrinsics`] registry.
//!
//! An intrinsic says
//!
//! - its name, and how the types it is overloaded on suffix it (`llvm.memcpy.p0.p0.i64`): [`Sig`];
//! - its signature (`ret` / `params`), which a declaration read is checked against;
//! - its properties ([`Prop`]: memory effects, `willreturn`, `speculatable`... as
//!   `Intrinsics.td` declares them), which `opt` reads;
//! - the older forms LLVM still reads and upgrades ([`Intrinsic::upgrade`]);
//! - how the legalizer lowers a call of it ([`Intrinsic::lower`]): into a libcall, into ordinary
//!   instructions, or kept for instruction selection on a target that has an instruction for it.
//!
//! Reading a module ([`Intrinsics::check`]) rejects a declaration of an `llvm.*` function the
//! registry does not hold, as MLIR rejects an op it has not registered. A target or a plugin adds
//! its own intrinsics with [`Intrinsics::register`].

mod expand;

mod aarch64;
mod abs;
mod acos;
mod asin;
mod assume;
mod atan;
mod atan2;
mod bswap;
mod ceil;
mod copysign;
mod cos;
mod cosh;
mod ctlz;
mod ctpop;
mod cttz;
mod dbg_assign;
mod dbg_declare;
mod dbg_label;
mod dbg_value;
mod debugtrap;
mod donothing;
mod eh_dwarf_cfa;
mod eh_exceptioncode;
mod eh_exceptionpointer;
mod eh_recoverfp;
mod eh_return_i32;
mod eh_return_i64;
mod eh_sjlj_callsite;
mod eh_sjlj_functioncontext;
mod eh_sjlj_longjmp;
mod eh_sjlj_lsda;
mod eh_sjlj_setjmp;
mod eh_sjlj_setup_dispatch;
mod eh_typeid_for;
mod eh_unwind_init;
mod exp;
mod exp10;
mod exp2;
mod expect;
mod expect_with_probability;
mod experimental_noalias_scope_decl;
mod fabs;
mod floor;
mod fma;
mod fmuladd;
mod fshl;
mod fshr;
mod invariant_end;
mod invariant_start;
mod is_constant;
mod lifetime_end;
mod lifetime_start;
mod load_relative;
mod log;
mod log10;
mod log2;
mod maximum;
mod maximumnum;
mod maxnum;
mod memcpy;
mod memcpy_element_unordered_atomic;
mod memcpy_inline;
mod memmove;
mod memmove_element_unordered_atomic;
mod memset;
mod memset_element_unordered_atomic;
mod memset_inline;
mod minimum;
mod minimumnum;
mod minnum;
mod nearbyint;
mod objectsize;
mod pow;
mod prefetch;
mod rint;
mod round;
mod roundeven;
mod sadd_sat;
mod sadd_with_overflow;
mod sideeffect;
mod sin;
mod sinh;
mod scmp;
mod smax;
mod smin;
mod smul_with_overflow;
mod sqrt;
mod ssub_sat;
mod ssub_with_overflow;
mod stackrestore;
mod stacksave;
mod tan;
mod tanh;
mod threadlocal_address;
mod trap;
mod trunc;
mod uadd_sat;
mod uadd_with_overflow;
mod ubsantrap;
mod ucmp;
mod umax;
mod umin;
mod umul_with_overflow;
mod usub_sat;
mod usub_with_overflow;
mod va_copy;
mod va_end;
mod va_start;
mod vector_reduce_add;
mod vector_reduce_and;
mod vector_reduce_fadd;
mod vector_reduce_fmax;
mod vector_reduce_fmaximum;
mod vector_reduce_fmin;
mod vector_reduce_fminimum;
mod vector_reduce_fmul;
mod vector_reduce_mul;
mod vector_reduce_or;
mod vector_reduce_smax;
mod vector_reduce_smin;
mod vector_reduce_umax;
mod vector_reduce_umin;
mod vector_reduce_xor;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::codegen::Legal;
use crate::ir::{ConstKind, Error, FloatKind, Function, FunctionType, Inst, InstId, Module, Op, Type, Value};
pub use expand::Expand;

/// A type of an intrinsic's signature, as `Intrinsics.td` writes it: a fixed one, one the
/// intrinsic is overloaded on (`llvm_any*_ty`: its type is in the name), or one that follows an
/// overloaded one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sig {
    /// `llvm_i1_ty`, `llvm_ptr_ty`, `llvm_metadata_ty`...: exactly this type.
    Fixed(Type),
    /// `llvm_anyint_ty`: an integer or a vector of them.
    AnyInt,
    /// `llvm_anyfloat_ty`: a float or a vector of them.
    AnyFloat,
    /// `llvm_anyptr_ty`
    AnyPtr,
    /// `llvm_anyvector_ty`
    AnyVector,
    /// `llvm_any_vector_int_ty`
    AnyVectorInt,
    /// `llvm_any_vector_float_ty`
    AnyVectorFloat,
    /// `llvm_any_ty`
    Any,
    /// `LLVMMatchType<n>`: the `n`th overloaded type.
    Match(u32),
    /// `LLVMScalarOrSameVectorWidth<n, elem>`: `elem`, or a vector of it as wide as the `n`th
    /// overloaded type when that is a vector.
    ScalarOrSameVectorWidth(u32, Type),
    /// `LLVMVectorElementType<n>`: the element of the `n`th overloaded type.
    VectorElementType(u32),
}

impl Sig {
    /// As the reference (`tests/fixtures/intrinsics.txt`) writes it.
    pub fn td(&self) -> String {
        match self {
            Self::Fixed(t) => String::from(match t {
                Type::Int(1) => "llvm_i1_ty",
                Type::Int(8) => "llvm_i8_ty",
                Type::Int(16) => "llvm_i16_ty",
                Type::Int(32) => "llvm_i32_ty",
                Type::Int(64) => "llvm_i64_ty",
                Type::Float(FloatKind::Float) => "llvm_float_ty",
                Type::Float(FloatKind::Double) => "llvm_double_ty",
                Type::Ptr(0) => "llvm_ptr_ty",
                Type::Metadata => "llvm_metadata_ty",
                Type::Token => "llvm_token_ty",
                Type::Void => "llvm_void_ty",
                _ => "?",
            }),
            Self::AnyInt => String::from("llvm_anyint_ty"),
            Self::AnyFloat => String::from("llvm_anyfloat_ty"),
            Self::AnyPtr => String::from("llvm_anyptr_ty"),
            Self::AnyVector => String::from("llvm_anyvector_ty"),
            Self::AnyVectorInt => String::from("llvm_any_vector_int_ty"),
            Self::AnyVectorFloat => String::from("llvm_any_vector_float_ty"),
            Self::Any => String::from("llvm_any_ty"),
            Self::Match(n) => format!("LLVMMatchType<OverloadIndex={n}>"),
            Self::ScalarOrSameVectorWidth(n, t) => format!("LLVMScalarOrSameVectorWidth<ElTy={},OverloadIndex={n}>", Self::Fixed(t.clone()).td()),
            Self::VectorElementType(n) => format!("LLVMVectorElementType<OverloadIndex={n}>"),
        }
    }

    /// Whether `t` is this type, the overloaded types bound so far in `bound` (a new one is
    /// pushed).
    pub fn bind(&self, t: &Type, bound: &mut Vec<Type>) -> bool {
        let push = |bound: &mut Vec<Type>, ok: bool| {
            if ok {
                bound.push(t.clone());
            }
            ok
        };
        match self {
            Self::Fixed(f) => f == t,
            Self::AnyInt => push(bound, t.scalar().is_int()),
            Self::AnyFloat => push(bound, t.scalar().is_float()),
            Self::AnyPtr => push(bound, t.is_ptr()),
            Self::AnyVector => push(bound, matches!(t, Type::Vector { .. })),
            Self::AnyVectorInt => push(bound, matches!(t, Type::Vector { elem, .. } if elem.is_int())),
            Self::AnyVectorFloat => push(bound, matches!(t, Type::Vector { elem, .. } if elem.is_float())),
            Self::Any => push(bound, !matches!(t, Type::Void | Type::Label | Type::Metadata)),
            Self::Match(n) => bound.get(*n as usize) == Some(t),
            Self::ScalarOrSameVectorWidth(n, e) => match bound.get(*n as usize) {
                Some(Type::Vector { len, scalable, .. }) => *t == Type::Vector { len: *len, scalable: *scalable, elem: alloc::boxed::Box::new(e.clone()) },
                Some(_) => t == e,
                None => false,
            },
            Self::VectorElementType(n) => matches!(bound.get(*n as usize), Some(Type::Vector { elem, .. }) if **elem == *t),
        }
    }

    /// Whether it is overloaded: its type is in the name.
    pub fn is_overloaded(&self) -> bool {
        matches!(self, Self::AnyInt | Self::AnyFloat | Self::AnyPtr | Self::AnyVector | Self::AnyVectorInt | Self::AnyVectorFloat | Self::Any)
    }
}

/// A property of an intrinsic, as `Intrinsics.td` declares it. An argument's is counted as LLVM's
/// attribute index: 1 is the first argument (`ArgIndex<0>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Prop {
    NoMem,
    ReadMem,
    WriteMem,
    ArgMemOnly,
    InaccessibleMemOnly,
    InaccessibleMemOrArgMemOnly,
    Speculatable,
    NoCreateUndefOrPoison,
    WillReturn,
    NoReturn,
    NoSync,
    Cold,
    Convergent,
    Commutative,
    HasSideEffects,
    /// `DefaultAttrsIntrinsic`: `nocallback nofree nosync willreturn`.
    DefaultAttrs,
    NoCapture(u32),
    NoAlias(u32),
    ReadOnly(u32),
    WriteOnly(u32),
    ImmArg(u32),
    NonNull(u32),
    NoUndef(u32),
    /// `Range<arg, lower, upper>`
    Range(u32, i64, i64),
}

impl Prop {
    /// As the reference writes it.
    pub fn td(&self) -> String {
        match self {
            Self::NoMem => String::from("IntrNoMem"),
            Self::ReadMem => String::from("IntrReadMem"),
            Self::WriteMem => String::from("IntrWriteMem"),
            Self::ArgMemOnly => String::from("IntrArgMemOnly"),
            Self::InaccessibleMemOnly => String::from("IntrInaccessibleMemOnly"),
            Self::InaccessibleMemOrArgMemOnly => String::from("IntrInaccessibleMemOrArgMemOnly"),
            Self::Speculatable => String::from("IntrSpeculatable"),
            Self::NoCreateUndefOrPoison => String::from("IntrNoCreateUndefOrPoison"),
            Self::WillReturn => String::from("IntrWillReturn"),
            Self::NoReturn => String::from("IntrNoReturn"),
            Self::NoSync => String::from("IntrNoSync"),
            Self::Cold => String::from("IntrCold"),
            Self::Convergent => String::from("IntrConvergent"),
            Self::Commutative => String::from("Commutative"),
            Self::HasSideEffects => String::from("IntrHasSideEffects"),
            Self::DefaultAttrs => String::from("DefaultAttrs"),
            Self::NoCapture(n) => format!("NoCapture<ArgNo={n}>"),
            Self::NoAlias(n) => format!("NoAlias<ArgNo={n}>"),
            Self::ReadOnly(n) => format!("ReadOnly<ArgNo={n}>"),
            Self::WriteOnly(n) => format!("WriteOnly<ArgNo={n}>"),
            Self::ImmArg(n) => format!("ImmArg<ArgNo={n},Default=NoDefault>"),
            Self::NonNull(n) => format!("NonNull<ArgNo={n}>"),
            Self::NoUndef(n) => format!("NoUndef<ArgNo={n}>"),
            Self::Range(n, lo, hi) => format!("Range<ArgNo={n},Lower={lo},Upper={hi}>"),
        }
    }
}

/// What lowering did with a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lowering {
    /// Left as it is: the target selects an instruction for it.
    Keep,
    /// Replaced by the instructions [`Expand`] made (a libcall, ordinary instructions, nothing).
    Expanded,
}

/// One LLVM intrinsic.
pub trait Intrinsic: Send + Sync {
    /// `llvm.memcpy`: the name without the overloaded types' suffix.
    fn name(&self) -> &str;

    /// The results' types (none, one, or a struct's fields when several).
    fn ret(&self) -> Vec<Sig>;

    /// The parameters' types.
    fn params(&self) -> Vec<Sig>;

    /// Its properties, in `Intrinsics.td`'s order.
    fn props(&self) -> Vec<Prop>;

    /// The target it belongs to (`aarch64`), or none.
    fn target(&self) -> &str {
        ""
    }

    /// What a call of it kept for the target ([`Lowering::Keep`]) is in the legalized function:
    /// the instruction the backends select; `None` when it is never kept.
    fn machine(&self) -> Option<crate::codegen::LegalOp> {
        None
    }

    /// An older form of a declaration (what an older LLVM writes) as this one: which of the old
    /// parameters `params` the call keeps, in order; `None` when it is not one.
    fn upgrade(&self, _params: &[Type]) -> Option<Vec<usize>> {
        None
    }

    /// Lowers a call before instruction selection.
    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error>;
}

/// The overloaded types of `i`'s signature `ret` / `params`, when `fty` is one of it.
fn overloads(i: &dyn Intrinsic, fty: &FunctionType) -> Option<Vec<Type>> {
    let mut bound = Vec::new();
    let ret = i.ret();
    let rets: Vec<Type> = match (&fty.ret, ret.len()) {
        (Type::Void, 0) => Vec::new(),
        (Type::Struct { fields, packed: false }, n) if n > 1 => fields.clone(),
        (t, 1) => alloc::vec![t.clone()],
        _ => return None,
    };
    if rets.len() != ret.len() || fty.vararg || fty.params.len() != i.params().len() {
        return None;
    }
    // the overloaded types first, in order (a dependent type may name a later one)
    let params = i.params();
    let all: Vec<(&Sig, &Type)> = ret.iter().zip(&rets).chain(params.iter().zip(&fty.params)).collect();
    for &(s, t) in &all {
        if (s.is_overloaded() || matches!(s, Sig::Fixed(_))) && !s.bind(t, &mut bound) {
            return None;
        }
    }
    for &(s, t) in &all {
        if !(s.is_overloaded() || matches!(s, Sig::Fixed(_))) && !s.bind(t, &mut bound) {
            return None;
        }
    }
    Some(bound)
}

/// A type as an intrinsic's name suffixes it (LLVM's `getMangledTypeStr`).
pub fn mangle(t: &Type) -> String {
    match t {
        Type::Void => String::from("isVoid"),
        Type::Int(n) => format!("i{n}"),
        Type::Float(k) => String::from(match k {
            FloatKind::Half => "f16",
            FloatKind::BFloat => "bf16",
            FloatKind::Float => "f32",
            FloatKind::Double => "f64",
            FloatKind::X86Fp80 => "f80",
            FloatKind::Fp128 => "f128",
            FloatKind::PpcFp128 => "ppcf128",
        }),
        Type::Ptr(n) => format!("p{n}"),
        Type::Label => String::from("label"),
        Type::Token => String::from("token"),
        Type::Metadata => String::from("Metadata"),
        Type::Array(n, e) => format!("a{n}{}", mangle(e)),
        Type::Vector { len, scalable, elem } => format!("{}v{len}{}", if *scalable { "nx" } else { "" }, mangle(elem)),
        Type::Struct { fields, .. } => {
            let mut s = String::from("sl_");
            for f in fields {
                s.push_str(&mangle(f));
            }
            s.push('s');
            s
        }
        Type::Target(t) => {
            let mut s = format!("t{}", t.name);
            for x in &t.types {
                s.push('_');
                s.push_str(&mangle(x));
            }
            for n in &t.ints {
                s.push_str(&format!("_{n}"));
            }
            s.push('t');
            s
        }
        Type::Named(n) => format!("s_{n}"),
        Type::Function(ft) => {
            let mut s = format!("f_{}", mangle(&ft.ret));
            for p in &ft.params {
                s.push_str(&mangle(p));
            }
            if ft.vararg {
                s.push_str("vararg");
            }
            s.push('f');
            s
        }
    }
}

/// `i`'s full name for the overloaded types `bound`: `llvm.memcpy.p0.p0.i64`.
pub fn full_name(i: &dyn Intrinsic, bound: &[Type]) -> String {
    let mut s = String::from(i.name());
    for t in bound {
        s.push('.');
        s.push_str(&mangle(t));
    }
    s
}

/// A typed pointer's mangling (`p0i8`) as an opaque one's (`p0`), component by component.
fn untyped_suffix(name: &str) -> String {
    name.split('.')
        .map(|c| match c.strip_prefix('p') {
            Some(rest) if rest.starts_with(|ch: char| ch.is_ascii_digit()) => {
                let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
                format!("p{digits}")
            }
            _ => String::from(c),
        })
        .collect::<Vec<_>>()
        .join(".")
}

/// The intrinsics a module may call, by name.
pub struct Intrinsics<'i> {
    by_name: BTreeMap<String, Box<dyn Intrinsic + 'i>>,
}

impl<'i> Intrinsics<'i> {
    /// None.
    pub fn empty() -> Self {
        Self { by_name: BTreeMap::new() }
    }

    /// Every intrinsic of `src/intrinsics/` (the target-specific ones of the targets built in).
    pub fn builtin() -> Self {
        let mut r = Self::empty();
        for i in builtin() {
            r.by_name.insert(String::from(i.name()), i);
        }
        r
    }

    /// Adds `i` (replacing one of its name).
    pub fn register(&mut self, i: Box<dyn Intrinsic + 'i>) {
        self.by_name.insert(String::from(i.name()), i);
    }

    pub fn len(&self) -> usize {
        self.by_name.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_name.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &(dyn Intrinsic + 'i)> {
        self.by_name.values().map(|b| &**b)
    }

    /// The intrinsic of exactly this base name (`llvm.memcpy`).
    pub fn get(&self, name: &str) -> Option<&(dyn Intrinsic + 'i)> {
        self.by_name.get(name).map(|b| &**b)
    }

    /// The intrinsics whose names `name` starts with, longest first (`llvm.memcpy.inline.p0...`
    /// is `llvm.memcpy.inline`, then `llvm.memcpy`).
    fn candidates(&self, name: &str) -> Vec<&(dyn Intrinsic + 'i)> {
        let mut out = Vec::new();
        let mut cut = name.len();
        loop {
            if let Some(i) = self.get(&name[..cut]) {
                out.push(i);
            }
            match name[..cut].rfind('.') {
                Some(d) => cut = d,
                None => return out,
            }
        }
    }

    /// The intrinsic a function of the full name `name` and type `fty` is, and its overloaded
    /// types.
    pub fn resolve(&self, name: &str, fty: &FunctionType) -> Option<(&(dyn Intrinsic + 'i), Vec<Type>)> {
        self.candidates(name).into_iter().find_map(|i| {
            let b = overloads(i, fty)?;
            (full_name(i, &b) == name).then_some((i, b))
        })
    }

    /// Checks the intrinsics `m` declares, upgrading older forms: each `llvm.*` declaration is a
    /// registered intrinsic of a type its signature admits, named with its overloaded types; a
    /// typed pointer's mangling (`p0i8`), an unsuffixed name of an overloaded one, and an
    /// intrinsic's own older form ([`Intrinsic::upgrade`]) become the current form, the calls with
    /// them.
    pub fn check(&self, m: &mut Module) -> Result<(), Error> {
        let mut renames: BTreeMap<String, (String, Option<Vec<usize>>)> = BTreeMap::new();
        for fi in 0..m.functions.len() {
            let f = &m.functions[fi];
            if !f.name.starts_with("llvm.") {
                continue;
            }
            if !f.is_declaration() {
                return Err(Error(format!("@{}: an intrinsic has no body", f.name)));
            }
            let fty = f.ty();
            if self.resolve(&f.name, &fty).is_some() {
                continue;
            }
            let cands = self.candidates(&f.name);
            if cands.is_empty() {
                return Err(Error(format!("@{}: not a registered intrinsic", f.name)));
            }
            let mut fixed = None;
            for i in &cands {
                if let Some(b) = overloads(*i, &fty) {
                    let full = full_name(*i, &b);
                    // `llvm.memcpy.p0i8.p0i8.i64`, `llvm.va_start`
                    if untyped_suffix(&f.name) == full || f.name == i.name() {
                        fixed = Some((full, None, fty.clone()));
                        break;
                    }
                }
                if let Some(keep) = i.upgrade(&fty.params) {
                    let new = FunctionType { ret: fty.ret.clone(), params: keep.iter().map(|&k| fty.params[k].clone()).collect(), vararg: false };
                    if let Some(b) = overloads(*i, &new) {
                        fixed = Some((full_name(*i, &b), Some(keep), new));
                        break;
                    }
                }
            }
            let Some((full, keep, new)) = fixed else {
                return Err(Error(format!("@{}: its type {} is not one of {}", f.name, Type::Function(Box::new(fty)), cands[0].name())));
            };
            let f = &mut m.functions[fi];
            renames.insert(f.name.clone(), (full.clone(), keep.clone()));
            f.name = full;
            if let Some(keep) = &keep {
                let old = core::mem::take(&mut f.params);
                f.params = keep.iter().map(|&k| old[k].clone()).collect();
            }
            debug_assert_eq!(f.ty(), new);
        }
        // two old forms may become one: keep one declaration of each name
        let mut seen = alloc::collections::BTreeSet::new();
        m.functions.retain(|f| !f.is_declaration() || !f.name.starts_with("llvm.") || seen.insert(f.name.clone()));
        if renames.is_empty() {
            return Ok(());
        }
        for f in &mut m.functions {
            for inst in &mut f.insts {
                let Op::Call(call) = &mut inst.op else { continue };
                let Some(Value::Const(c)) = inst.args.first_mut() else { continue };
                let ConstKind::Global(name) = &mut c.kind else { continue };
                let Some((new, keep)) = renames.get(name.as_str()) else { continue };
                *name = new.clone();
                if let Some(keep) = keep {
                    let old: Vec<Value> = inst.args.drain(1..).collect();
                    inst.args.extend(keep.iter().map(|&k| old[k].clone()));
                    let old_attrs = core::mem::take(&mut call.attrs.args);
                    call.attrs.args = keep.iter().map(|&k| old_attrs.get(k).cloned().unwrap_or_default()).collect();
                    if let Type::Function(ft) = &mut call.fty {
                        let ps = core::mem::take(&mut ft.params);
                        ft.params = keep.iter().map(|&k| ps[k].clone()).collect();
                    }
                }
            }
        }
        Ok(())
    }

    /// Lowers every intrinsic call of `m` for a target of `legal`: what a call expands into is
    /// lowered in turn; the libcalls made are declared.
    pub fn lower(&self, m: &mut Module, legal: &Legal) -> Result<(), Error> {
        let mut decls: Vec<Function> = Vec::new();
        for f in &mut m.functions {
            if f.is_declaration() {
                continue;
            }
            let mut work: Vec<InstId> = f.walk().map(|(_, i)| i).collect();
            work.reverse();
            while let Some(i) = work.pop() {
                let Some((name, fty)) = intrinsic_call(f, i) else { continue };
                let Some((intr, bound)) = self.resolve(&name, &fty) else {
                    return Err(Error(format!("@{}: a call of {name}, which is not a registered intrinsic of that type", f.name)));
                };
                let Some(b) = f.layout.iter().copied().find(|&b| f.block(b).insts.contains(&i)) else { continue };
                let mut x = Expand::new(f, b, i, legal, bound, &mut decls);
                let r = intr.lower(&mut x).map_err(|e| Error(format!("{name}: {}", e.0)))?;
                if r == Lowering::Expanded {
                    let made = x.finish()?;
                    work.extend(made.into_iter().rev());
                }
            }
        }
        for d in decls {
            if !m.functions.iter().any(|f| f.name == d.name) {
                m.functions.push(d);
            }
        }
        Ok(())
    }
}

/// The callee's name and type of `i`, when it calls an `llvm.*` function.
pub fn intrinsic_call(f: &Function, i: InstId) -> Option<(String, FunctionType)> {
    let inst: &Inst = f.inst(i);
    let Op::Call(call) = &inst.op else { return None };
    let Some(Value::Const(c)) = inst.args.first() else { return None };
    let ConstKind::Global(name) = &c.kind else { return None };
    if !name.starts_with("llvm.") {
        return None;
    }
    let Type::Function(ft) = &call.fty else { return None };
    Some((name.clone(), (**ft).clone()))
}

/// Every built-in intrinsic.
fn builtin<'i>() -> Vec<Box<dyn Intrinsic + 'i>> {
    let mut v: Vec<Box<dyn Intrinsic + 'i>> = alloc::vec![
        Box::new(abs::Abs),
        Box::new(acos::Acos),
        Box::new(asin::Asin),
        Box::new(assume::Assume),
        Box::new(atan::Atan),
        Box::new(atan2::Atan2),
        Box::new(bswap::Bswap),
        Box::new(ceil::Ceil),
        Box::new(copysign::Copysign),
        Box::new(cos::Cos),
        Box::new(cosh::Cosh),
        Box::new(ctlz::Ctlz),
        Box::new(ctpop::Ctpop),
        Box::new(cttz::Cttz),
        Box::new(dbg_assign::DbgAssign),
        Box::new(dbg_declare::DbgDeclare),
        Box::new(dbg_label::DbgLabel),
        Box::new(dbg_value::DbgValue),
        Box::new(debugtrap::Debugtrap),
        Box::new(donothing::Donothing),
        Box::new(eh_dwarf_cfa::EhDwarfCfa),
        Box::new(eh_exceptioncode::EhExceptioncode),
        Box::new(eh_exceptionpointer::EhExceptionpointer),
        Box::new(eh_recoverfp::EhRecoverfp),
        Box::new(eh_return_i32::EhReturnI32),
        Box::new(eh_return_i64::EhReturnI64),
        Box::new(eh_sjlj_callsite::EhSjljCallsite),
        Box::new(eh_sjlj_functioncontext::EhSjljFunctioncontext),
        Box::new(eh_sjlj_longjmp::EhSjljLongjmp),
        Box::new(eh_sjlj_lsda::EhSjljLsda),
        Box::new(eh_sjlj_setjmp::EhSjljSetjmp),
        Box::new(eh_sjlj_setup_dispatch::EhSjljSetupDispatch),
        Box::new(eh_typeid_for::EhTypeidFor),
        Box::new(eh_unwind_init::EhUnwindInit),
        Box::new(exp::Exp),
        Box::new(exp10::Exp10),
        Box::new(exp2::Exp2),
        Box::new(expect::Expect),
        Box::new(expect_with_probability::ExpectWithProbability),
        Box::new(experimental_noalias_scope_decl::ExperimentalNoaliasScopeDecl),
        Box::new(fabs::Fabs),
        Box::new(floor::Floor),
        Box::new(fma::Fma),
        Box::new(fmuladd::Fmuladd),
        Box::new(fshl::Fshl),
        Box::new(fshr::Fshr),
        Box::new(invariant_end::InvariantEnd),
        Box::new(invariant_start::InvariantStart),
        Box::new(is_constant::IsConstant),
        Box::new(lifetime_end::LifetimeEnd),
        Box::new(lifetime_start::LifetimeStart),
        Box::new(load_relative::LoadRelative),
        Box::new(log::Log),
        Box::new(log10::Log10),
        Box::new(log2::Log2),
        Box::new(maximum::Maximum),
        Box::new(maximumnum::Maximumnum),
        Box::new(maxnum::Maxnum),
        Box::new(memcpy::Memcpy),
        Box::new(memcpy_element_unordered_atomic::MemcpyElementUnorderedAtomic),
        Box::new(memcpy_inline::MemcpyInline),
        Box::new(memmove::Memmove),
        Box::new(memmove_element_unordered_atomic::MemmoveElementUnorderedAtomic),
        Box::new(memset::Memset),
        Box::new(memset_element_unordered_atomic::MemsetElementUnorderedAtomic),
        Box::new(memset_inline::MemsetInline),
        Box::new(minimum::Minimum),
        Box::new(minimumnum::Minimumnum),
        Box::new(minnum::Minnum),
        Box::new(nearbyint::Nearbyint),
        Box::new(objectsize::Objectsize),
        Box::new(pow::Pow),
        Box::new(prefetch::Prefetch),
        Box::new(rint::Rint),
        Box::new(round::Round),
        Box::new(roundeven::Roundeven),
        Box::new(sadd_sat::SaddSat),
        Box::new(sadd_with_overflow::SaddWithOverflow),
        Box::new(sideeffect::Sideeffect),
        Box::new(sin::Sin),
        Box::new(sinh::Sinh),
        Box::new(scmp::Scmp),
        Box::new(smax::Smax),
        Box::new(smin::Smin),
        Box::new(smul_with_overflow::SmulWithOverflow),
        Box::new(sqrt::Sqrt),
        Box::new(ssub_sat::SsubSat),
        Box::new(ssub_with_overflow::SsubWithOverflow),
        Box::new(stackrestore::Stackrestore),
        Box::new(stacksave::Stacksave),
        Box::new(tan::Tan),
        Box::new(tanh::Tanh),
        Box::new(threadlocal_address::ThreadlocalAddress),
        Box::new(trap::Trap),
        Box::new(trunc::Trunc),
        Box::new(uadd_sat::UaddSat),
        Box::new(uadd_with_overflow::UaddWithOverflow),
        Box::new(ubsantrap::Ubsantrap),
        Box::new(ucmp::Ucmp),
        Box::new(umax::Umax),
        Box::new(umin::Umin),
        Box::new(umul_with_overflow::UmulWithOverflow),
        Box::new(usub_sat::UsubSat),
        Box::new(usub_with_overflow::UsubWithOverflow),
        Box::new(va_copy::VaCopy),
        Box::new(va_end::VaEnd),
        Box::new(va_start::VaStart),
        Box::new(vector_reduce_add::VectorReduceAdd),
        Box::new(vector_reduce_and::VectorReduceAnd),
        Box::new(vector_reduce_fadd::VectorReduceFadd),
        Box::new(vector_reduce_fmax::VectorReduceFmax),
        Box::new(vector_reduce_fmaximum::VectorReduceFmaximum),
        Box::new(vector_reduce_fmin::VectorReduceFmin),
        Box::new(vector_reduce_fminimum::VectorReduceFminimum),
        Box::new(vector_reduce_fmul::VectorReduceFmul),
        Box::new(vector_reduce_mul::VectorReduceMul),
        Box::new(vector_reduce_or::VectorReduceOr),
        Box::new(vector_reduce_smax::VectorReduceSmax),
        Box::new(vector_reduce_smin::VectorReduceSmin),
        Box::new(vector_reduce_umax::VectorReduceUmax),
        Box::new(vector_reduce_umin::VectorReduceUmin),
        Box::new(vector_reduce_xor::VectorReduceXor),
    ];
    v.extend(aarch64::intrinsics());
    v
}

#[cfg(test)]
mod testing;

#[cfg(test)]
pub(crate) use testing::{arm64, arm64_neon, check_err, checked, expect, lower, lower_err, matches_reference, riscv32, x86_64};

#[cfg(test)]
mod tests {
    use alloc::boxed::Box;
    use alloc::string::ToString;
    use alloc::vec;
    use alloc::vec::Vec;

    use super::{Expand, Intrinsic, Intrinsics, Lowering, Prop, Sig};
    use crate::intrinsics::{check_err, expect, matches_reference, x86_64};
    use crate::ir::{self, BinOp, Error};

    /// Every intrinsic `src/codegen/legal/lower.rs` handled is registered (`scripts/intrinsics.list`).
    #[test]
    fn the_list_is_registered() {
        let r = Intrinsics::builtin();
        for name in include_str!("../../scripts/intrinsics.list").lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
            if name.starts_with("llvm.aarch64.") && !cfg!(feature = "target.aarch64") {
                continue;
            }
            assert!(r.get(name).is_some(), "{name} is not registered");
        }
    }

    /// Every registered intrinsic's signature, properties and target are the reference's.
    #[test]
    fn every_registered_one_is_the_reference() {
        let r = Intrinsics::builtin();
        assert!(!r.is_empty());
        for i in r.iter() {
            matches_reference(i);
        }
    }

    #[test]
    fn an_unregistered_intrinsic_is_an_error() {
        expect(
            "intrinsics::an_unregistered_intrinsic_is_an_error",
            &check_err("declare void @llvm.no.such.thing(i32)\n\ndefine void @t() {\n  call void @llvm.no.such.thing(i32 0)\n  ret void\n}\n"),
            "@llvm.no.such.thing: not a registered intrinsic",
        );
    }

    /// What a plugin registers: `llvm.test.twice`, `a + a`.
    struct Twice;

    impl Intrinsic for Twice {
        fn name(&self) -> &str {
            "llvm.test.twice"
        }
        fn ret(&self) -> Vec<Sig> {
            vec![Sig::AnyInt]
        }
        fn params(&self) -> Vec<Sig> {
            vec![Sig::Match(0)]
        }
        fn props(&self) -> Vec<Prop> {
            vec![Prop::NoMem]
        }
        fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
            let a = x.arg(0);
            let r = x.bin(BinOp::Add, a.clone(), a);
            x.replace(r);
            Ok(Lowering::Expanded)
        }
    }

    #[test]
    fn a_registered_intrinsic_is_read_and_lowered() {
        let src = "declare i16 @llvm.test.twice.i16(i16)\n\ndefine i16 @t(i16 %a) {\n  %1 = call i16 @llvm.test.twice.i16(i16 %a)\n  ret i16 %1\n}\n";
        let mut m = ir::parse(src).unwrap();
        assert!(Intrinsics::builtin().check(&mut m).is_err());
        let mut r = Intrinsics::builtin();
        let n = r.len();
        r.register(Box::new(Twice));
        assert_eq!(r.len(), n + 1);
        r.check(&mut m).unwrap();
        r.lower(&mut m, &x86_64()).unwrap();
        let out = m.functions.iter().find(|f| f.name == "t").unwrap().to_string();
        expect("intrinsics::a_registered_intrinsic_is_read_and_lowered", &out, "define i16 @t(i16 %a) {\n  %1 = add i16 %a, %a\n  ret i16 %1\n}\n");
    }
}
