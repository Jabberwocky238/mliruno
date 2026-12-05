//! The declarations of the functions a pass calls anew, as LLVM makes them: an intrinsic's with
//! its attributes (`Intrinsics.td`), a C library function's with what LLVM's
//! `getOrInsertLibFunc` gives it (`inferNonMandatoryLibFuncAttrs`).

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::{Attr, Function, FunctionType, Param, ParamAttrs};

/// What LLVM gives the intrinsics that read and write their pointer arguments only.
const ARGMEM: &str = "nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)";

/// What LLVM gives the intrinsics of no side effect.
const PURE: &str =
    "nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)";

/// The intrinsics known, by the prefix of their names: the attributes of their parameters and
/// their own.
const INTRINSICS: &[(&str, &[&str], &str)] = &[
    ("llvm.memcpy.", &["noalias writeonly captures(none)", "noalias readonly captures(none)", "", "immarg"], ARGMEM),
    ("llvm.memmove.", &["writeonly captures(none)", "readonly captures(none)", "", "immarg"], ARGMEM),
    ("llvm.memset.", &["writeonly captures(none)", "", "", "immarg"], "nocallback nofree nosync nounwind willreturn memory(argmem: write)"),
    ("llvm.stacksave.", &[], "nocallback nofree nosync nounwind willreturn"),
    ("llvm.stackrestore.", &[], "nocallback nofree nosync nounwind willreturn"),
    ("llvm.va_start.", &[], "nocallback nofree nosync nounwind willreturn"),
    ("llvm.va_end.", &[], "nocallback nofree nosync nounwind willreturn"),
    ("llvm.va_copy.", &[], "nocallback nofree nosync nounwind willreturn"),
    ("llvm.eh.typeid.for.", &[], "nounwind memory(none)"),
    ("llvm.lifetime.start.", &["captures(none)"], ARGMEM),
    ("llvm.lifetime.end.", &["captures(none)"], ARGMEM),
    ("llvm.abs.", &["", "immarg"], "nocallback nofree nosync nounwind speculatable willreturn memory(none)"),
    ("llvm.log.", &[], PURE),
    ("llvm.log2.", &[], PURE),
    ("llvm.log10.", &[], PURE),
    ("llvm.exp2.", &[], PURE),
    ("llvm.scmp.", &[], PURE),
    ("llvm.ucmp.", &[], PURE),
    ("llvm.smax.", &[], PURE),
    ("llvm.smin.", &[], PURE),
    ("llvm.umax.", &[], PURE),
    ("llvm.umin.", &[], PURE),
];

/// The library functions known: the attributes of their results, of their parameters and
/// their own.
const LIBRARY: &[(&str, &str, &[&str], &str)] = &[
    ("strcpy", "", &["noalias returned writeonly", "noalias readonly captures(none)"], ARGMEM),
    (
        "memcmp",
        "",
        &["captures(none)", "captures(none)", ""],
        "nocallback nofree nosync nounwind willreturn memory(argmem: read)",
    ),
    (
        "snprintf",
        "noundef",
        &["noalias noundef writeonly captures(none)", "noundef", "noundef readonly captures(none)"],
        "nofree nounwind",
    ),
    ("__memcpy_chk", "", &[], "nounwind"),
    ("puts", "noundef", &["noundef readonly captures(none)"], "nofree nounwind"),
    ("putchar", "noundef", &["noundef"], "nofree nounwind"),
    ("bcmp", "", &["captures(none)", "captures(none)", ""], "nocallback nofree nosync nounwind willreturn memory(argmem: read)"),
    ("strlen", "", &["captures(none)"], "nocallback nofree nosync nounwind willreturn memory(argmem: read)"),
];

/// The attributes of intrinsic `name` (overloaded types or not): of its result, of its
/// parameters, its own; `None` for one not known.
pub(super) fn intrinsic_attrs(name: &str) -> Option<(&'static str, &'static [&'static str], &'static str)> {
    let base = super::intrinsic_base(name);
    let table = super::intrinsic_attrs::INTRINSIC_ATTRS;
    if let Ok(k) = table.binary_search_by(|e| e.0.cmp(base)) {
        let (_, r, p, a) = table[k];
        return Some((r, p, a));
    }
    INTRINSICS.iter().find(|k| name.starts_with(k.0) || name == k.0.trim_end_matches('.')).map(|&(_, p, a)| ("", p, a))
}

/// The declaration of `name`, of type `ty`, a pass calls.
pub(crate) fn declaration(name: &str, ty: &FunctionType) -> Function {
    let (ret, params, attrs) = if let Some(x) = name.starts_with("llvm.").then(|| intrinsic_attrs(name)).flatten() {
        x
    } else if let Some((_, r, p, a)) = LIBRARY.iter().find(|k| k.0 == name) {
        (*r, *p, *a)
    } else {
        ("", &[][..], "")
    };
    // a three-way compare is -1, 0 or 1
    let three_way = (name.starts_with("llvm.scmp.") || name.starts_with("llvm.ucmp."))
        .then(|| ty.ret.scalar().int_bits())
        .flatten()
        .map(|w| alloc::format!("range(i{w} -1, 2)"));
    let ret = three_way.as_deref().unwrap_or(ret);
    Function {
        name: name.to_string(),
        ret: ty.ret.clone(),
        ret_attrs: param_attrs(ret),
        params: ty
            .params
            .iter()
            .enumerate()
            .map(|(k, t)| Param { ty: t.clone(), attrs: param_attrs(params.get(k).copied().unwrap_or("")), name: None })
            .collect(),
        vararg: ty.vararg,
        suffix: words(attrs),
        ..Function::default()
    }
}

/// The attributes written `s`.
fn param_attrs(s: &str) -> ParamAttrs {
    let mut out = ParamAttrs::default();
    for w in words(s) {
        out.add(match w.as_str() {
            "noundef" => Attr::NoUndef,
            "signext" => Attr::SignExt,
            "zeroext" => Attr::ZeroExt,
            "inreg" => Attr::InReg,
            _ => Attr::Other(w),
        });
    }
    out
}

/// The attributes of `s`, each a word or a word with its parenthesized argument.
fn words(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut depth = 0;
    let mut word = String::new();
    for c in s.chars() {
        match c {
            ' ' if depth == 0 => {
                if !word.is_empty() {
                    out.push(core::mem::take(&mut word));
                }
                continue;
            }
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        word.push(c);
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

/// The locations of a `memory` attribute but `other`, in LLVM's order
/// (`MemoryEffects::locations`).
const LOCATIONS: &[&str] = &["argmem", "inaccessiblemem", "errnomem", "target_mem0", "target_mem1"];

/// The accesses written: `none`, `read`, `write`, `readwrite` as 0 to 3 (LLVM's `ModRefInfo`).
const MOD_REF: &[&str] = &["none", "read", "write", "readwrite"];

/// The accesses of `memory(...)`: of each of [`LOCATIONS`], then of `other`.
fn memory_of(w: &str) -> Option<[usize; 6]> {
    let inner = w.strip_prefix("memory(")?.strip_suffix(')')?;
    let mut out = [0; 6];
    for part in inner.split(',') {
        let part = part.trim();
        match part.split_once(':') {
            None => out = [MOD_REF.iter().position(|m| *m == part)?; 6],
            Some((loc, m)) => {
                let m = MOD_REF.iter().position(|x| *x == m.trim())?;
                match loc.trim() {
                    "target_mem" => (out[3], out[4]) = (m, m),
                    "other" => out[5] = m,
                    l => out[LOCATIONS.iter().position(|x| *x == l)?] = m,
                }
            }
        }
    }
    Some(out)
}

/// `memory(...)` of the accesses, as LLVM writes it.
fn memory_text(me: [usize; 6]) -> String {
    let other = me[5];
    let all = me.iter().fold(0, |a, m| a | m);
    let mut parts: Vec<String> = Vec::new();
    if other != 0 || all == other {
        parts.push(MOD_REF[other].to_string());
    }
    let mut target = false;
    for (k, loc) in LOCATIONS.iter().enumerate() {
        if me[k] == other {
            continue;
        }
        if k >= 3 && me[3] == me[4] {
            if !target {
                parts.push(alloc::format!("target_mem: {}", MOD_REF[me[k]]));
                target = true;
            }
            continue;
        }
        parts.push(alloc::format!("{loc}: {}", MOD_REF[me[k]]));
    }
    alloc::format!("memory({})", parts.join(", "))
}

/// Two `memory(...)` attributes met (LLVM's `MemoryEffects` `&`), if both are understood.
pub(super) fn memory_meet(a: &str, b: &str) -> Option<String> {
    let (x, y) = (memory_of(a)?, memory_of(b)?);
    let mut me = [0; 6];
    for k in 0..6 {
        me[k] = x[k] & y[k];
    }
    Some(memory_text(me))
}
