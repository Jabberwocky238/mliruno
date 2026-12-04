//! What LLVM's reader makes of intrinsics of an older form (`UpgradeCallsToIntrinsic`), the part
//! of it there is: `llvm.lifetime.start` / `.end` of a size and a pointer as those of the
//! pointer alone, marking an `alloca` (the marker of anything else dropped); intrinsics named
//! as of typed pointers (`llvm.memcpy.p0i8.p0i8.i64`, `llvm.stacksave`) renamed as now
//! (`remangleIntrinsicFunction`); the declarations of the new form at the module's end.

use alloc::string::String;
use alloc::vec::Vec;

use super::{Call, CastOp, InstId, ConstKind, Constant, Function, FunctionType, Inst, Module, Op, Type, Value, declaration};

/// The module's intrinsics of an older form upgraded, in the order it declares them.
pub(super) fn upgrade(m: &mut Module) {
    let mut k = 0;
    while k < m.functions.len() {
        let name = m.functions[k].name.clone();
        let base = ["llvm.lifetime.start", "llvm.lifetime.end"].into_iter().find(|b| name.starts_with(b));
        let Some(base) = base else {
            if let Some(wanted) = remangled(&m.functions[k]) {
                remangle(m, k, &wanted);
            } else {
                k += 1;
            }
            continue;
        };
        let old = &m.functions[k];
        let new = match old.params.len() {
            2 => {
                let ty = old.params[1].ty.clone();
                let Type::Ptr(space) = ty else {
                    k += 1;
                    continue;
                };
                let ft = FunctionType { ret: Type::Void, params: alloc::vec![ty], vararg: false };
                Some(declaration(&alloc::format!("{base}.p{space}"), &ft))
            }
            // `.i64` of one argument, an invalid intrinsic an older upgrade made: dropped
            1 if name.ends_with(".i64") => None,
            _ => {
                k += 1;
                continue;
            }
        };
        let mut more: Vec<Function> = Vec::new();
        for f in &mut m.functions {
            let changed = if new.is_some() { calls(f, &name, base, &mut more) } else { drop_calls(f, &name) };
            if changed {
                compact(f);
            }
        }
        m.functions.remove(k);
        for f in new.into_iter().chain(more) {
            m.declare(f);
        }
    }
}

/// The calls of `old` in `f`.
fn calls_of(f: &Function, old: &str) -> Vec<(super::BlockId, super::InstId)> {
    f.walk()
        .filter(|&(_, i)| {
            let inst = f.inst(i);
            matches!(inst.op, Op::Call(_))
                && matches!(inst.args.first(), Some(Value::Const(Constant { kind: ConstKind::Global(n), .. })) if n == old)
        })
        .collect()
}

/// Whether `f` has calls of `old`, dropped.
fn drop_calls(f: &mut Function, old: &str) -> bool {
    let found = calls_of(f, old);
    for &(b, i) in &found {
        f.remove(b, i);
    }
    !found.is_empty()
}

/// `f`'s instructions made anew in their order, as read: those dropped gone.
fn compact(f: &mut Function) {
    let order: Vec<InstId> = f.walk().map(|(_, i)| i).collect();
    let mut new_id = alloc::vec![None; f.insts.len()];
    for (k, i) in order.iter().enumerate() {
        new_id[i.0 as usize] = Some(InstId(k as u32));
    }
    let mut insts = Vec::with_capacity(order.len());
    for &i in &order {
        let mut inst = f.inst(i).clone();
        for a in &mut inst.args {
            if let Value::Inst(d) = a {
                *d = new_id[d.0 as usize].expect("a value of an instruction kept");
            }
        }
        insts.push(inst);
    }
    f.insts = insts;
    for b in &mut f.blocks {
        for i in &mut b.insts {
            *i = new_id[i.0 as usize].expect("an instruction kept");
        }
    }
}

/// The calls of `old` in `f` made calls of `base` on the `alloca` their pointer is (through
/// casts and offsets of 0), of the intrinsic of its type (declared in `more` if not yet), or
/// dropped.
fn calls(f: &mut Function, old: &str, base: &str, more: &mut Vec<Function>) -> bool {
    let found = calls_of(f, old);
    let any = !found.is_empty();
    for (b, i) in found {
        let Some(a) = f.inst(i).args.get(2).and_then(|p| alloca_of(f, p)) else {
            f.remove(b, i);
            continue;
        };
        let ty = f.value_type(&a);
        let Type::Ptr(space) = ty else {
            f.remove(b, i);
            continue;
        };
        let name: String = alloc::format!("{base}.p{space}");
        let ft = FunctionType { ret: Type::Void, params: alloc::vec![ty], vararg: false };
        if !more.iter().any(|d| d.name == name) {
            more.push(declaration(&name, &ft));
        }
        let mut call = Call { fty: Type::Function(alloc::boxed::Box::new(ft)), ..Call::default() };
        // as read: the attributes of each argument, none
        call.attrs.args.push(super::ParamAttrs::default());
        *f.inst_mut(i) = Inst { op: Op::Call(call), ty: Type::Void, args: alloc::vec![Value::Const(Constant::global(name)), a], name: None };
    }
    any
}

/// The `alloca` `p` is, through casts and `getelementptr`s of 0 (LLVM's
/// `stripPointerCasts`).
fn alloca_of(f: &Function, p: &Value) -> Option<Value> {
    let mut v = p.clone();
    loop {
        let Value::Inst(i) = v else { return None };
        let inst = f.inst(i);
        match &inst.op {
            Op::Alloca { .. } => return Some(Value::Inst(i)),
            Op::Cast(CastOp::BitCast | CastOp::AddrSpaceCast, _) => v = inst.args[0].clone(),
            Op::Gep { .. } if inst.args[1..].iter().all(|x| x.as_int() == Some(0)) => v = inst.args[0].clone(),
            _ => return None,
        }
    }
}

/// The intrinsics of a pointer overloaded, with what their names are made of now: `R` the
/// result's type, a digit that parameter's (longer names before those they begin with).
const MANGLED: &[(&str, &str)] = &[
    ("llvm.memcpy", "012"),
    ("llvm.memmove", "012"),
    ("llvm.memset", "02"),
    ("llvm.stacksave", "R"),
    ("llvm.stackrestore", "0"),
    ("llvm.va_start", "0"),
    ("llvm.va_end", "0"),
    ("llvm.va_copy", "0"),
    ("llvm.eh.typeid.for", "0"),
];

/// The name declaration `f`, an intrinsic of `MANGLED`, has now, if not its own (LLVM's
/// `Intrinsic::getName` of its overloaded types).
fn remangled(f: &Function) -> Option<String> {
    let &(base, parts) = MANGLED.iter().find(|(b, _)| f.name == *b || f.name.strip_prefix(b).is_some_and(|r| r.starts_with('.')))?;
    // `.element.unordered.atomic`, `.inline`: others
    let rest = &f.name[base.len()..];
    if rest.starts_with(".element") || rest.starts_with(".inline") {
        return None;
    }
    let mut name = String::from(base);
    for c in parts.chars() {
        let ty = match c {
            'R' => &f.ret,
            d => &f.params.get(d.to_digit(10)? as usize)?.ty,
        };
        match ty {
            Type::Ptr(space) => name.push_str(&alloc::format!(".p{space}")),
            Type::Int(w) => name.push_str(&alloc::format!(".i{w}")),
            _ => return None,
        }
    }
    (name != f.name).then_some(name)
}

/// Declaration `k` renamed `wanted`: its calls of the declaration of that name (made at the
/// module's end with the intrinsic's attributes, unless there is one), it gone.
fn remangle(m: &mut Module, k: usize, wanted: &str) {
    let old = m.functions.remove(k);
    for f in &mut m.functions {
        for inst in &mut f.insts {
            for a in &mut inst.args {
                if let Value::Const(Constant { kind: ConstKind::Global(n), .. }) = a
                    && *n == old.name
                {
                    *n = String::from(wanted);
                }
            }
        }
    }
    let ft = FunctionType { ret: old.ret.clone(), params: old.params.iter().map(|p| p.ty.clone()).collect(), vararg: old.vararg };
    m.declare(declaration(wanted, &ft));
}
