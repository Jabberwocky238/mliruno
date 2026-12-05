//! What LLVM's reader makes of intrinsics of an older form (`UpgradeCallsToIntrinsic`), the part
//! of it there is: `llvm.lifetime.start` / `.end` of a size and a pointer as those of the
//! pointer alone, marking an `alloca` (the marker of anything else dropped); intrinsics named
//! as of typed pointers (`llvm.memcpy.p0i8.p0i8.i64`, `llvm.stacksave`) renamed as now
//! (`remangleIntrinsicFunction`); the declarations of the new form at the module's end.

use alloc::string::String;
use alloc::vec::Vec;

use super::{Call, CastOp, InstId, ConstKind, Constant, Function, FunctionType, Inst, Module, Op, Type, Value, declaration};

/// The module's intrinsics of an older form upgraded, in the order it declares them; first those
/// it calls and does not declare declared.
pub(super) fn upgrade(m: &mut Module) {
    debug_records(m);
    declare_called(m);
    intrinsic_attributes(m);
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

/// The intrinsics overloaded, with the types their names are made of: `R` the result's type, `a`
/// and `b` its fields', a digit that parameter's (LLVM's `Intrinsic::getIntrinsicSignature`).
const OVERLOADED: &[(&str, &str)] = &[
    ("llvm.abs", "R"),
    ("llvm.bitreverse", "R"),
    ("llvm.bswap", "R"),
    ("llvm.canonicalize", "R"),
    ("llvm.ceil", "R"),
    ("llvm.copysign", "R"),
    ("llvm.cos", "R"),
    ("llvm.cosh", "R"),
    ("llvm.ctlz", "R"),
    ("llvm.ctpop", "R"),
    ("llvm.cttz", "R"),
    ("llvm.exp", "R"),
    ("llvm.exp10", "R"),
    ("llvm.exp2", "R"),
    ("llvm.expect", "R"),
    ("llvm.expect.with.probability", "R"),
    ("llvm.experimental.constrained.fadd", "R"),
    ("llvm.experimental.constrained.fcmp", "0"),
    ("llvm.experimental.constrained.fcmps", "0"),
    ("llvm.experimental.constrained.fdiv", "R"),
    ("llvm.experimental.constrained.fma", "R"),
    ("llvm.experimental.constrained.fmul", "R"),
    ("llvm.experimental.constrained.fpext", "R0"),
    ("llvm.experimental.constrained.fptosi", "R0"),
    ("llvm.experimental.constrained.fptoui", "R0"),
    ("llvm.experimental.constrained.fptrunc", "R0"),
    ("llvm.experimental.constrained.frem", "R"),
    ("llvm.experimental.constrained.fsub", "R"),
    ("llvm.experimental.constrained.sitofp", "R0"),
    ("llvm.experimental.constrained.sqrt", "R"),
    ("llvm.experimental.constrained.uitofp", "R0"),
    ("llvm.experimental.get.vector.length", "0"),
    ("llvm.experimental.memset.pattern", "012"),
    ("llvm.fabs", "R"),
    ("llvm.floor", "R"),
    ("llvm.fma", "R"),
    ("llvm.fmuladd", "R"),
    ("llvm.fptosi.sat", "R0"),
    ("llvm.fptoui.sat", "R0"),
    ("llvm.fptrunc.round", "R0"),
    ("llvm.frexp", "ab"),
    ("llvm.fshl", "R"),
    ("llvm.fshr", "R"),
    ("llvm.get.active.lane.mask", "R0"),
    ("llvm.is.constant", "0"),
    ("llvm.is.fpclass", "0"),
    ("llvm.ldexp", "R1"),
    ("llvm.llrint", "R0"),
    ("llvm.llround", "R0"),
    ("llvm.log", "R"),
    ("llvm.log10", "R"),
    ("llvm.log2", "R"),
    ("llvm.lrint", "R0"),
    ("llvm.lround", "R0"),
    ("llvm.maximum", "R"),
    ("llvm.maximumnum", "R"),
    ("llvm.maxnum", "R"),
    ("llvm.minimum", "R"),
    ("llvm.minimumnum", "R"),
    ("llvm.minnum", "R"),
    ("llvm.nearbyint", "R"),
    ("llvm.pow", "R"),
    ("llvm.powi", "R1"),
    ("llvm.ptrmask", "R1"),
    ("llvm.rint", "R"),
    ("llvm.round", "R"),
    ("llvm.roundeven", "R"),
    ("llvm.sadd.sat", "R"),
    ("llvm.sadd.with.overflow", "0"),
    ("llvm.scmp", "R0"),
    ("llvm.sin", "R"),
    ("llvm.sinh", "R"),
    ("llvm.smax", "R"),
    ("llvm.smin", "R"),
    ("llvm.smul.with.overflow", "0"),
    ("llvm.sqrt", "R"),
    ("llvm.sshl.sat", "R"),
    ("llvm.ssub.sat", "R"),
    ("llvm.ssub.with.overflow", "0"),
    ("llvm.tan", "R"),
    ("llvm.tanh", "R"),
    ("llvm.threadlocal.address", "R"),
    ("llvm.trunc", "R"),
    ("llvm.uadd.sat", "R"),
    ("llvm.uadd.with.overflow", "0"),
    ("llvm.ucmp", "R0"),
    ("llvm.umax", "R"),
    ("llvm.umin", "R"),
    ("llvm.umul.with.overflow", "0"),
    ("llvm.ushl.sat", "R"),
    ("llvm.usub.sat", "R"),
    ("llvm.usub.with.overflow", "0"),
    ("llvm.vector.reduce.add", "0"),
    ("llvm.vector.reduce.and", "0"),
    ("llvm.vector.reduce.fadd", "1"),
    ("llvm.vector.reduce.fmax", "0"),
    ("llvm.vector.reduce.fmaximum", "0"),
    ("llvm.vector.reduce.fmin", "0"),
    ("llvm.vector.reduce.fminimum", "0"),
    ("llvm.vector.reduce.fmul", "1"),
    ("llvm.vector.reduce.mul", "0"),
    ("llvm.vector.reduce.or", "0"),
    ("llvm.vector.reduce.smax", "0"),
    ("llvm.vector.reduce.smin", "0"),
    ("llvm.vector.reduce.umax", "0"),
    ("llvm.vector.reduce.umin", "0"),
    ("llvm.vector.reduce.xor", "0"),
];

/// Intrinsic `name` without the types it is overloaded on (`llvm.scmp` of `llvm.scmp.i8.i32`).
pub(crate) fn intrinsic_base(name: &str) -> &str {
    let mut base = name;
    while let Some((b, t)) = base.rsplit_once('.')
        && is_type_part(t)
    {
        base = b;
    }
    base
}

/// Whether `s` is a type as an intrinsic's name has one (`i32`, `v4f32`, `p0`, `nxv2i64`).
fn is_type_part(s: &str) -> bool {
    let s = s.strip_prefix("nx").unwrap_or(s);
    let num = |r: &str| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit());
    if let Some(r) = s.strip_prefix('v') {
        let d = r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len());
        return d > 0 && is_type_part(&r[d..]);
    }
    s == "bf16" || s == "isVoid" || s.strip_prefix('i').is_some_and(num) || s.strip_prefix('f').is_some_and(num) || s.strip_prefix('p').is_some_and(num)
}

/// The name of intrinsic `name` called as of `ft`, made of its overloaded types (LLVM's
/// `Intrinsic::getName`); `name` if it is not one of `OVERLOADED`, or has more to it than types.
fn mangled(name: &str, ft: &FunctionType) -> String {
    let found = OVERLOADED
        .iter()
        .filter(|(b, _)| name == *b || name.strip_prefix(b).and_then(|r| r.strip_prefix('.')).is_some_and(|r| r.split('.').all(is_type_part)))
        .max_by_key(|(b, _)| b.len());
    let Some(&(base, parts)) = found else { return String::from(name) };
    let mut out = String::from(base);
    for c in parts.chars() {
        let ty = match c {
            'R' => Some(&ft.ret),
            'a' | 'b' => match &ft.ret {
                Type::Struct { fields, .. } => fields.get(usize::from(c == 'b')),
                _ => None,
            },
            d => d.to_digit(10).and_then(|d| ft.params.get(d as usize)),
        };
        let Some(ty) = ty else { return String::from(name) };
        out.push('.');
        out.push_str(&crate::intrinsics::mangle(ty));
    }
    out
}

/// The intrinsics the module calls and does not declare declared at its end, of the names their
/// overloaded types make: by name, and the calls of one name last first (LLVM's
/// `validateEndOfModule` on its forward references, a map of their uses).
fn declare_called(m: &mut Module) {
    let mut called: alloc::collections::BTreeMap<String, Vec<(usize, InstId)>> = alloc::collections::BTreeMap::new();
    for (k, f) in m.functions.iter().enumerate() {
        for (_, i) in f.walk() {
            let inst = f.inst(i);
            if !matches!(inst.op, Op::Call(_)) {
                continue;
            }
            if let Some(Value::Const(Constant { kind: ConstKind::Global(n), .. })) = inst.args.first()
                && n.starts_with("llvm.")
                && m.function(n).is_none()
                && !m.globals.iter().any(|g| g.name == *n)
            {
                called.entry(n.clone()).or_default().push((k, i));
            }
        }
    }
    for uses in called.into_values() {
        for (k, i) in uses.into_iter().rev() {
            let inst = m.functions[k].inst_mut(i);
            let Op::Call(c) = &inst.op else { continue };
            let Type::Function(ft) = &c.fty else { continue };
            let ft = (**ft).clone();
            let Some(Value::Const(Constant { kind: ConstKind::Global(n), .. })) = inst.args.first_mut() else { continue };
            let wanted = mangled(n, &ft);
            n.clone_from(&wanted);
            if m.function(&wanted).is_none() {
                m.declare(declaration(&wanted, &ft));
            }
        }
    }
}

/// Each declaration of an intrinsic known with the intrinsic's attributes in place of those it
/// is written with (LLVM gives a function of an intrinsic's name its attributes), the scmp's
/// range of its result as wide as it.
fn intrinsic_attributes(m: &mut Module) {
    for k in 0..m.functions.len() {
        let f = &m.functions[k];
        if !f.is_declaration() || !f.name.starts_with("llvm.") || super::declare::intrinsic_attrs(&f.name).is_none() {
            continue;
        }
        let ft = FunctionType { ret: f.ret.clone(), params: f.params.iter().map(|p| p.ty.clone()).collect(), vararg: f.vararg };
        let d = declaration(&f.name, &ft);
        let f = &mut m.functions[k];
        f.ret_attrs = d.ret_attrs;
        for (p, q) in f.params.iter_mut().zip(d.params) {
            p.attrs = q.attrs;
        }
        // its own attributes the intrinsic's, in a group as a declaration made has them; what is
        // not an attribute kept
        f.suffix.retain(|w| !super::module::is_fn_attr(w));
        f.groups.clear();
        if !d.suffix.is_empty() {
            let g = m.group(d.suffix);
            m.functions[k].groups = alloc::vec![g];
        }
    }
}

/// The calls of `llvm.dbg.value` / `.declare` / `.assign` / `.label` gone, and their
/// declarations: LLVM's reader makes them debug records, of metadata, which is not kept.
fn debug_records(m: &mut Module) {
    let debug = |n: &str| matches!(n, "llvm.dbg.value" | "llvm.dbg.declare" | "llvm.dbg.assign" | "llvm.dbg.label");
    for f in &mut m.functions {
        let found: Vec<(super::BlockId, InstId)> = f
            .walk()
            .filter(|&(_, i)| matches!(f.inst(i).op, Op::Call(_)) && matches!(f.inst(i).args.first(), Some(Value::Const(Constant { kind: ConstKind::Global(n), .. })) if debug(n)))
            .collect();
        for &(b, i) in &found {
            f.remove(b, i);
        }
        if !found.is_empty() {
            compact(f);
        }
    }
    m.functions.retain(|f| !(f.is_declaration() && debug(&f.name)));
}
