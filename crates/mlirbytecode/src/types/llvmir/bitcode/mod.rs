//! LLVM bitcode (`.bc`): the same module the `.ll` parser reads (`super::parse::Module`), in
//! LLVM's binary form. `write` encodes one (version 2: relative value ids, names in `STRTAB`);
//! `read` decodes what LLVM (clang) or `write` produced, metadata and debug records skipped.

mod bits;
mod read;
mod write;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

pub use read::read;
pub use write::write;

use super::parse::{Kind, Ty};

pub const IDENTIFICATION: u64 = 13;
pub const MODULE: u64 = 8;
pub const PARAMATTR: u64 = 9;
pub const PARAMATTR_GROUP: u64 = 10;
pub const CONSTANTS: u64 = 11;
pub const FUNCTION: u64 = 12;
pub const TYPES: u64 = 17;
pub const STRTAB: u64 = 23;

/// Binary operators by their bitcode number; the float form shares it.
pub const BINOPS: [(&str, &str); 13] = [
    ("add", "fadd"),
    ("sub", "fsub"),
    ("mul", "fmul"),
    ("udiv", ""),
    ("sdiv", "fdiv"),
    ("urem", ""),
    ("srem", "frem"),
    ("shl", ""),
    ("lshr", ""),
    ("ashr", ""),
    ("and", ""),
    ("or", ""),
    ("xor", ""),
];

pub const CASTS: [&str; 13] = ["trunc", "zext", "sext", "fptoui", "fptosi", "uitofp", "sitofp", "fptrunc", "fpext", "ptrtoint", "inttoptr", "bitcast", "addrspacecast"];

pub const RMW: [&str; 23] = [
    "xchg", "add", "sub", "and", "nand", "or", "xor", "max", "min", "umax", "umin", "fadd", "fsub", "fmax", "fmin", "uinc_wrap", "udec_wrap", "usub_cond", "usub_sat", "fmaximum", "fminimum", "fmaximumnum", "fminimumnum",
];

pub const ORDERINGS: [&str; 7] = ["", "unordered", "monotonic", "acquire", "release", "acq_rel", "seq_cst"];

/// `fcmp` predicates 0..=15; `icmp`'s are 32..=41.
pub const FCMP: [&str; 16] = ["false", "oeq", "ogt", "oge", "olt", "ole", "one", "ord", "uno", "ueq", "ugt", "uge", "ult", "ule", "une", "true"];
pub const ICMP: [&str; 10] = ["eq", "ne", "ugt", "uge", "ult", "ule", "sgt", "sge", "slt", "sle"];

pub fn linkage_code(l: Option<&str>) -> u64 {
    match l.unwrap_or("external") {
        "weak" => 16,
        "appending" => 2,
        "internal" => 3,
        "linkonce" => 18,
        "extern_weak" => 7,
        "common" => 8,
        "private" => 9,
        "weak_odr" => 17,
        "linkonce_odr" => 19,
        "available_externally" => 12,
        _ => 0,
    }
}

pub fn linkage_name(c: u64) -> Option<String> {
    let s = match c {
        1 | 16 => "weak",
        2 => "appending",
        3 => "internal",
        4 | 18 => "linkonce",
        7 => "extern_weak",
        8 => "common",
        9 | 13 | 14 => "private",
        10 | 17 => "weak_odr",
        11 | 15 | 19 => "linkonce_odr",
        12 => "available_externally",
        _ => return None,
    };
    Some(String::from(s))
}

pub fn ordering_code(o: &str) -> u64 {
    ORDERINGS.iter().position(|x| *x == o).unwrap_or(6) as u64
}

/// Whether `t` is a float type or a vector of floats (picks `fadd` over `add`).
pub fn is_fp(t: &Ty) -> bool {
    match t {
        Ty::Half | Ty::BFloat | Ty::Float | Ty::Double | Ty::Fp80 | Ty::Fp128 => true,
        Ty::Vector { elem, .. } => is_fp(elem),
        _ => false,
    }
}

/// A named struct's body.
pub fn resolve<'t>(t: &'t Ty, types: &'t BTreeMap<String, Option<Ty>>) -> &'t Ty {
    match t {
        Ty::Named(n) => match types.get(n) {
            Some(Some(b)) => resolve(b, types),
            _ => t,
        },
        _ => t,
    }
}

/// The type at `idx` inside the aggregate `t`.
pub fn index_ty(t: &Ty, idx: &[u32], types: &BTreeMap<String, Option<Ty>>) -> Ty {
    let mut cur = t.clone();
    for &i in idx {
        cur = match resolve(&cur, types) {
            Ty::Struct { fields, .. } => fields.get(i as usize).cloned().unwrap_or(Ty::Void),
            Ty::Array(_, e) | Ty::Vector { elem: e, .. } => (**e).clone(),
            _ => Ty::Void,
        };
    }
    cur
}

/// The type of the value an instruction defines; `None` when it defines none.
pub fn result_ty(k: &Kind, types: &BTreeMap<String, Option<Ty>>) -> Option<Ty> {
    let vec_of = |like: &Ty, elem: Ty| match like {
        Ty::Vector { n, scalable, .. } => Ty::Vector { n: *n, scalable: *scalable, elem: alloc::boxed::Box::new(elem) },
        _ => elem,
    };
    let t = match k {
        Kind::Ret(_) | Kind::Br(_) | Kind::CondBr(..) | Kind::Switch(..) | Kind::Unreachable | Kind::Resume(_) | Kind::Store { .. } | Kind::Fence(_) => return None,
        Kind::Bin { a, .. } | Kind::FNeg(a) | Kind::Freeze(a) => a.ty.clone(),
        Kind::ICmp { a, .. } | Kind::FCmp { a, .. } => vec_of(&a.ty, Ty::Int(1)),
        Kind::Cast { to, .. } => to.clone(),
        Kind::Select(_, a, _) => a.ty.clone(),
        Kind::Alloca { .. } => Ty::Ptr(0),
        Kind::Load { ty, .. } => ty.clone(),
        Kind::Gep { base, idx, .. } => match (&base.ty, idx.iter().find(|i| matches!(i.ty, Ty::Vector { .. }))) {
            (Ty::Vector { .. }, _) => base.ty.clone(),
            (_, Some(v)) => vec_of(&v.ty, base.ty.clone()),
            _ => base.ty.clone(),
        },
        Kind::Call { ret, .. } | Kind::Invoke { ret, .. } => ret.clone(),
        Kind::LandingPad { ty, .. } | Kind::Phi { ty, .. } => ty.clone(),
        Kind::ExtractValue(a, idx) => index_ty(&a.ty, idx, types),
        Kind::InsertValue(a, ..) => a.ty.clone(),
        Kind::ExtractElement(v, _) => match &v.ty {
            Ty::Vector { elem, .. } => (**elem).clone(),
            t => t.clone(),
        },
        Kind::InsertElement(v, ..) => v.ty.clone(),
        Kind::ShuffleVector(a, _, mask) => match &a.ty {
            Ty::Vector { scalable, elem, .. } => Ty::Vector { n: mask.len() as u32, scalable: *scalable, elem: elem.clone() },
            t => t.clone(),
        },
        Kind::VaArg(_, t) => t.clone(),
        Kind::AtomicRmw { v, .. } => v.ty.clone(),
        Kind::CmpXchg { cmp, .. } => Ty::Struct { packed: false, fields: alloc::vec![cmp.ty.clone(), Ty::Int(1)] },
    };
    if t == Ty::Void { None } else { Some(t) }
}

/// The bitcode inside `bytes`, past a wrapper header if it has one.
pub fn payload(bytes: &[u8]) -> Option<&[u8]> {
    if bytes.starts_with(b"BC\xC0\xDE") {
        return Some(bytes);
    }
    if bytes.starts_with(&[0xDE, 0xC0, 0x17, 0x0B]) && bytes.len() >= 20 {
        let off = u32::from_le_bytes(bytes[8..12].try_into().ok()?) as usize;
        let len = u32::from_le_bytes(bytes[12..16].try_into().ok()?) as usize;
        return bytes.get(off..off + len);
    }
    None
}

/// The bytes of a record's operands that are characters.
pub fn chars(ops: &[u64]) -> Vec<u8> {
    ops.iter().map(|&c| c as u8).collect()
}
