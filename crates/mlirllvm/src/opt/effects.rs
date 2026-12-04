//! What a call does, by its attributes and its callee's (LLVM's `CallBase` attribute queries:
//! `getMemoryEffects`, `doesNotThrow`, `willReturn`).

use alloc::string::String;
use alloc::vec::Vec;

use crate::ir::{ConstKind, Constant, Function, InstId, Module, Op, Value};

/// The function attributes of call `i`, as written: on it, in its groups, its callee's.
pub(super) fn call_attrs(module: &Module, f: &Function, i: InstId) -> Vec<String> {
    let inst = f.inst(i);
    let (Op::Call(c) | Op::Invoke { call: c, .. }) = &inst.op else { return Vec::new() };
    let mut out: Vec<String> = c.attrs.func.clone();
    let groups = |gs: &[String], out: &mut Vec<String>| {
        for g in gs {
            if let Some(a) = module.attr_groups.get(g) {
                out.extend(a.iter().cloned());
            }
        }
    };
    groups(&c.attrs.groups, &mut out);
    if let Some(Value::Const(Constant { kind: ConstKind::Global(n), .. })) = inst.args.first()
        && let Some(g) = module.function(n)
    {
        out.extend(g.suffix.iter().cloned());
        groups(&g.groups, &mut out);
    }
    out
}

/// What a call's attributes say it does to memory (LLVM's `MemoryEffects`): (writes, reads,
/// only through its pointer arguments).
pub(super) fn memory_effects(attrs: &[String]) -> (bool, bool, bool) {
    let has = |k: &str| attrs.iter().any(|a| a == k);
    if has("readnone") {
        return (false, false, false);
    }
    if has("readonly") {
        return (false, true, has("argmemonly"));
    }
    let Some(mem) = attrs.iter().find_map(|a| a.strip_prefix("memory(").and_then(|r| r.strip_suffix(')'))) else {
        return (true, true, false);
    };
    let effect = |e: &str| match e.trim() {
        "none" => (false, false),
        "read" => (false, true),
        "write" => (true, false),
        _ => (true, true),
    };
    let (mut other, mut arg) = ((false, false), None);
    for part in mem.split(',') {
        match part.split_once(':') {
            None => other = effect(part),
            Some((loc, e)) if loc.trim() == "argmem" => arg = Some(effect(e)),
            Some((_, e)) => {
                let (w, r) = effect(e);
                other = (other.0 | w, other.1 | r);
            }
        }
    }
    let arg = arg.unwrap_or(other);
    (other.0 | arg.0, other.1 | arg.1, other == (false, false))
}

/// What call (or invoke) `i` does to memory: (writes, reads); `None` if `i` is no call. A pure
/// intrinsic touches none.
pub(super) fn call_memory(module: &Module, f: &Function, i: InstId) -> Option<(bool, bool)> {
    if !matches!(f.inst(i).op, Op::Call(_) | Op::Invoke { .. }) {
        return None;
    }
    if super::simplify::pure_call(f.inst(i)) {
        return Some((false, false));
    }
    let (writes, reads, _) = memory_effects(&call_attrs(module, f, i));
    Some((writes, reads))
}

/// Whether call `i` has the function attribute `keyword` (`nounwind`, `willreturn`).
pub(super) fn call_is(module: &Module, f: &Function, i: InstId, keyword: &str) -> bool {
    super::simplify::pure_call(f.inst(i)) || call_attrs(module, f, i).iter().any(|a| a == keyword)
}
