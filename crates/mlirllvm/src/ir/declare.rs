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
];

/// The declaration of `name`, of type `ty`, a pass calls.
pub(crate) fn declaration(name: &str, ty: &FunctionType) -> Function {
    let (ret, params, attrs) = if let Some((_, p, a)) = INTRINSICS.iter().find(|k| name.starts_with(k.0)) {
        ("", *p, *a)
    } else if let Some((_, r, p, a)) = LIBRARY.iter().find(|k| k.0 == name) {
        (*r, *p, *a)
    } else {
        ("", &[][..], "")
    };
    // a three-way compare is -1, 0 or 1
    let three_way = (name.starts_with("llvm.scmp.") || name.starts_with("llvm.ucmp."))
        .then(|| ty.ret.int_bits())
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
        out.add(if w == "noundef" { Attr::NoUndef } else { Attr::Other(w) });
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
