//! LLVM's `BasicAA` on two accesses, the part of it there is: each pointer taken apart into an
//! object, a constant offset and variable indices times their scales
//! (`DecomposeGEPExpression`, with `GetLinearExpression` through `add` / `sub` / `mul` / `shl`
//! / `or disjoint` by constants and extensions); into the same object, one subtracted from the
//! other (`subtractDecomposedGEPs`); then the constant offsets compared, or the offset modulo
//! the scales' greatest common divisor (`aliasGEP`). Two distinct allocas or globals, or an
//! argument and an alloca, do not alias.
//!
//! One variable index known not zero (`isKnownNonZero`) keeps the offset at least its scale
//! away.
//!
//! Not (yet): known bits and ranges of the indices, `nuw` offsets, GEPs of constants, phis and
//! selects, `noalias` arguments, escapes.

use alloc::vec::Vec;

use crate::codegen::{Layout, Shape};
use crate::ir::{BinOp, CastOp, ConstExpr, ConstKind, Constant, Function, Module, Op, Type, Value, sign_extend};

/// LLVM's `MaxLookupSearchDepth`.
const MAX_LOOKUP: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Alias {
    No,
    May,
    Partial,
    Must,
}

/// How a variable index reaches the index width.
#[derive(Clone, Copy, PartialEq)]
enum Ext {
    None,
    Sign,
    Zero,
}

/// A value, extended (LLVM's `CastedValue`): `width` its own bits.
#[derive(Clone, PartialEq)]
struct Casted {
    v: Value,
    ext: Ext,
    width: u32,
}

impl Casted {
    /// A constant of the value's type as the index it makes.
    fn evaluate(&self, c: u128) -> i64 {
        let c = c & mask(self.width);
        match self.ext {
            Ext::Zero => c as i64,
            Ext::None | Ext::Sign => sign_extend(c, self.width) as i64,
        }
    }

    /// LLVM's `canDistributeOver`.
    fn distributes(&self, nuw: bool, nsw: bool) -> bool {
        (self.ext != Ext::Zero || nuw) && (self.ext != Ext::Sign || nsw)
    }
}

fn mask(w: u32) -> u128 {
    if w >= 128 {
        u128::MAX
    } else {
        (1u128 << w) - 1
    }
}

/// `val * scale + offset` (LLVM's `LinearExpression`).
struct Linear {
    val: Casted,
    scale: i64,
    offset: i64,
    nsw: bool,
}

impl Linear {
    fn of(val: Casted) -> Self {
        Linear {
            val,
            scale: 1,
            offset: 0,
            nsw: true,
        }
    }

    fn mul(self, by: i64, nsw: bool) -> Self {
        let keep = self.nsw && (by == 1 || (nsw && self.offset == 0));
        Linear {
            scale: self.scale.wrapping_mul(by),
            offset: self.offset.wrapping_mul(by),
            nsw: keep,
            ..self
        }
    }
}

/// A variable index (LLVM's `VariableGEPIndex`).
struct Var {
    val: Casted,
    scale: i64,
    nsw: bool,
}

/// A pointer taken apart (LLVM's `DecomposedGEP`).
struct Decomposed {
    base: Value,
    offset: i64,
    vars: Vec<Var>,
}

fn linear(f: &Function, val: Casted, depth: u32) -> Linear {
    if depth >= MAX_LOOKUP {
        return Linear::of(val);
    }
    let Value::Inst(i) = &val.v else {
        return Linear::of(val);
    };
    let inst = f.inst(*i);
    match &inst.op {
        Op::Bin(op, flags) => {
            let Some(c) = inst.args[1].as_const().and_then(super::fold::int) else {
                return Linear::of(val);
            };
            let rhs = val.evaluate(c.1);
            let (nuw, nsw) = match op {
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Shl => (flags.int.nuw, flags.int.nsw),
                _ => (true, true),
            };
            if !val.distributes(nuw, nsw) {
                return Linear::of(val);
            }
            let inner = Casted {
                v: inst.args[0].clone(),
                ..val.clone()
            };
            match op {
                BinOp::Or if !flags.int.disjoint => Linear::of(val),
                BinOp::Add | BinOp::Or => {
                    let e = linear(f, inner, depth + 1);
                    Linear {
                        offset: e.offset.wrapping_add(rhs),
                        nsw: e.nsw && nsw,
                        ..e
                    }
                }
                BinOp::Sub => {
                    let e = linear(f, inner, depth + 1);
                    Linear {
                        offset: e.offset.wrapping_sub(rhs),
                        nsw: e.nsw && nsw,
                        ..e
                    }
                }
                BinOp::Mul => linear(f, inner, depth + 1).mul(rhs, nsw),
                BinOp::Shl if (0..i64::from(val.width)).contains(&rhs) => {
                    let e = linear(f, inner, depth + 1);
                    Linear {
                        offset: e.offset.wrapping_shl(rhs as u32),
                        scale: e.scale.wrapping_shl(rhs as u32),
                        nsw: e.nsw && nsw,
                        ..e
                    }
                }
                _ => Linear::of(val),
            }
        }
        // one extension deep: the value's own width
        Op::Cast(op @ (CastOp::SExt | CastOp::ZExt), _)
            if val.ext == Ext::None || (val.ext == Ext::Sign) == (*op == CastOp::SExt) =>
        {
            let Type::Int(w) = f.value_type(&inst.args[0]) else {
                return Linear::of(val);
            };
            let ext = if *op == CastOp::SExt {
                Ext::Sign
            } else {
                Ext::Zero
            };
            linear(
                f,
                Casted {
                    v: inst.args[0].clone(),
                    ext,
                    width: w,
                },
                depth + 1,
            )
        }
        _ => Linear::of(val),
    }
}

/// LLVM's `isIntrinsicReturningPointerAliasingArgumentWithoutCapturing`, the generic
/// intrinsics of it: an `llvm.threadlocal.address` but in a coroutine to split, the invariant
/// group's.
fn returns_argument(f: &Function, inst: &crate::ir::Inst) -> bool {
    let Some(Value::Const(crate::ir::Constant {
        kind: ConstKind::Global(n),
        ..
    })) = inst.args.first()
    else {
        return false;
    };
    if n.starts_with("llvm.threadlocal.address.") {
        return !f.suffix.iter().any(|a| a == "presplitcoroutine");
    }
    n.starts_with("llvm.launder.invariant.group.") || n.starts_with("llvm.strip.invariant.group.")
}

fn decompose(f: &Function, layout: &Layout, p: &Value) -> Decomposed {
    let mut d = Decomposed {
        base: p.clone(),
        offset: 0,
        vars: Vec::new(),
    };
    for _ in 0..MAX_LOOKUP {
        // a constant gep or bitcast too (LLVM's `GEPOperator`, `Operator`)
        if let Value::Const(Constant { kind: ConstKind::Expr(e), .. }) = d.base.clone() {
            match &*e {
                ConstExpr::Gep { elem, flags, base, indices } => {
                    let idx: Vec<Value> = indices.iter().cloned().map(Value::Const).collect();
                    if !gep(f, layout, elem, flags.inbounds || flags.nusw, &idx, &mut d) {
                        break;
                    }
                    d.base = Value::Const(base.clone());
                    continue;
                }
                ConstExpr::Cast { op: CastOp::BitCast, v } => {
                    d.base = Value::Const(v.clone());
                    continue;
                }
                _ => break,
            }
        }
        let Value::Inst(i) = &d.base else { break };
        let inst = f.inst(*i);
        match &inst.op {
            Op::Cast(CastOp::BitCast, _) => d.base = inst.args[0].clone(),
            Op::Phi { .. } if inst.args.len() == 1 => d.base = inst.args[0].clone(),
            // an intrinsic returning its argument (`getArgumentAliasingToReturnedPointer`)
            Op::Call(_) if returns_argument(f, inst) => d.base = inst.args[1].clone(),
            Op::Gep { elem, flags } => {
                if !gep(
                    f,
                    layout,
                    elem,
                    flags.inbounds || flags.nusw,
                    &inst.args[1..],
                    &mut d,
                ) {
                    break;
                }
                d.base = inst.args[0].clone();
            }
            _ => break,
        }
    }
    d
}

/// Adds a GEP's indices into `elem` to `d`; false (`d` as it was) where they cannot be.
fn gep(
    f: &Function,
    layout: &Layout,
    elem: &Type,
    nusw: bool,
    indices: &[Value],
    d: &mut Decomposed,
) -> bool {
    let mut offset = d.offset;
    let mut vars: Vec<Var> = Vec::new();
    let mut cur = elem.clone();
    for (k, idx) in indices.iter().enumerate() {
        let stride = if k == 0 {
            layout.size(&cur).ok()
        } else {
            match layout.shape(&cur) {
                Ok(Shape::Struct(fields, packed)) => {
                    let Some(n) = idx.as_int() else { return false };
                    let Some(off) = layout
                        .offsets(&fields, packed)
                        .ok()
                        .and_then(|o| o.get(n as usize).copied())
                    else {
                        return false;
                    };
                    offset = offset.wrapping_add(off as i64);
                    cur = fields[n as usize].clone();
                    continue;
                }
                Ok(Shape::Array(_, e) | Shape::Vector(_, e)) => {
                    cur = e;
                    layout.size(&cur).ok()
                }
                _ => None,
            }
        };
        let Some(stride) = stride else { return false };
        let stride = stride as i64;
        let Type::Int(w) = f.value_type(idx) else {
            return false;
        };
        if let Some(c) = idx.as_const().and_then(super::fold::int) {
            offset = offset.wrapping_add((sign_extend(c.1, w) as i64).wrapping_mul(stride));
            continue;
        }
        let ext = if w < 64 { Ext::Sign } else { Ext::None };
        let e = linear(
            f,
            Casted {
                v: idx.clone(),
                ext,
                width: w,
            },
            0,
        )
        .mul(stride, nusw);
        offset = offset.wrapping_add(e.offset);
        vars.push(Var {
            val: e.val,
            scale: e.scale,
            nsw: e.nsw,
        });
    }
    d.offset = offset;
    for v in vars {
        match d.vars.iter().position(|x| x.val == v.val) {
            Some(k) => {
                let scale = d.vars[k].scale.wrapping_add(v.scale);
                d.vars.remove(k);
                if scale != 0 {
                    d.vars.push(Var {
                        val: v.val,
                        scale,
                        nsw: false,
                    });
                }
            }
            None if v.scale != 0 => d.vars.push(v),
            None => {}
        }
    }
    true
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// `p` as an object and a constant byte offset into it, if its offset is constant.
pub(super) fn constant_offset(f: &Function, layout: &Layout, p: &Value) -> Option<(Value, i64)> {
    let d = decompose(f, layout, p);
    d.vars.is_empty().then_some((d.base, d.offset))
}

/// `isDereferenceableAndAlignedPointer` of `size` bytes at `p`, aligned to `align`: into a
/// global or an `alloca` at a constant offset.
pub(super) fn dereferenceable(f: &Function, module: &Module, layout: &Layout, p: &Value, size: u64, align: u64) -> bool {
    let Some((base, offset)) = constant_offset(f, layout, p) else { return false };
    if offset < 0 || !(offset as u64).is_multiple_of(align.max(1)) {
        return false;
    }
    let (bytes, base_align) = match &base {
        Value::Const(Constant { kind: ConstKind::Global(n), .. }) => {
            let Some(g) = module.global(n) else { return false };
            if g.linkage.as_deref() == Some("extern_weak") {
                return false;
            }
            let Ok(bytes) = layout.store_size(&g.ty) else { return false };
            let a = g.align.or_else(|| layout.align(&g.ty).ok()).unwrap_or(1);
            (bytes, a)
        }
        Value::Inst(i) => {
            let Op::Alloca { elem, align: a, .. } = &f.inst(*i).op else { return false };
            let count = match f.inst(*i).args.first() {
                None => 1,
                Some(c) => match c.as_int() {
                    Some(n) => n as u64,
                    None => return false,
                },
            };
            let Ok(s) = layout.size(elem) else { return false };
            (s * count, a.or_else(|| layout.align(elem).ok()).unwrap_or(1))
        }
        _ => return false,
    };
    base_align >= align && offset as u64 + size <= bytes
}

/// What is known of an access of `ps` bytes at `p` and one of `qs` at `q`.
pub(super) fn alias(
    f: &Function,
    layout: &Layout,
    p: &Value,
    ps: u64,
    q: &Value,
    qs: u64,
) -> Alias {
    if p == q {
        return Alias::Must;
    }
    let (mut a, mut b) = (decompose(f, layout, p), decompose(f, layout, q));
    if a.base != b.base {
        let identified = |v: &Value| match v {
            Value::Inst(i) => matches!(f.inst(*i).op, Op::Alloca { .. }),
            Value::Const(c) => matches!(c.kind, ConstKind::Global(_)),
            Value::Arg(_) => false,
        };
        let local =
            |v: &Value| matches!(v, Value::Inst(i) if matches!(f.inst(*i).op, Op::Alloca { .. }));
        let (x, y) = (&a.base, &b.base);
        if (identified(x) && identified(y))
            || (matches!(x, Value::Arg(_)) && local(y))
            || (matches!(y, Value::Arg(_)) && local(x))
        {
            return Alias::No;
        }
        return Alias::May;
    }
    let (mut s1, mut s2) = (ps, qs);
    if a.vars.len() < b.vars.len() {
        core::mem::swap(&mut a, &mut b);
        core::mem::swap(&mut s1, &mut s2);
    }
    // a - b
    a.offset = a.offset.wrapping_sub(b.offset);
    for src in b.vars {
        match a.vars.iter().position(|x| x.val == src.val) {
            Some(k) if a.vars[k].scale == src.scale => {
                a.vars.remove(k);
            }
            Some(k) => {
                a.vars[k].scale = a.vars[k].scale.wrapping_sub(src.scale);
                a.vars[k].nsw = false;
            }
            None => a.vars.push(Var {
                val: src.val,
                scale: src.scale,
                nsw: src.nsw,
            }),
        }
    }
    // the first access at `a.offset` (and the variables), `s1` bytes; the second at 0, `s2`
    if a.vars.is_empty() {
        let off = a.offset;
        return if off == 0 && s1 == s2 {
            Alias::Must
        } else if off.wrapping_add(s1 as i64) <= 0 || off >= s2 as i64 {
            Alias::No
        } else {
            Alias::Partial
        };
    }
    let mut g = 0u64;
    for v in &a.vars {
        let scale = if v.nsw {
            v.scale.unsigned_abs()
        } else {
            1u64 << v.scale.trailing_zeros().min(63)
        };
        g = gcd(g, scale);
    }
    if g == 0 || g > i64::MAX as u64 {
        return Alias::May;
    }
    let m = a.offset.rem_euclid(g as i64) as u64;
    if m >= s2 && g - m >= s1 {
        return Alias::No;
    }
    // one variable index known not zero: the offset is at least its scale away
    // (`MinAbsVarIndex`)
    if let [v] = &a.vars[..]
        && v.nsw
    {
        let min = v.scale.unsigned_abs() as i128;
        let (lo, hi) = (i128::from(a.offset) - min, i128::from(a.offset) + min);
        if lo < 0 && -lo >= i128::from(s1) && hi >= i128::from(s2) && non_zero(f, &v.val.v, 0) {
            return Alias::No;
        }
    }
    Alias::May
}

/// LLVM's `isKnownNonZero`, the part of it there is: a constant, a `phi` of values not zero
/// (looked into one level deep), an `add nuw` or an `or` of a value not zero, an extension of
/// one, a value with a bit known set.
fn non_zero(f: &Function, v: &Value, depth: u32) -> bool {
    if let Some((_, c)) = v.as_const().and_then(super::fold::int) {
        return c != 0;
    }
    // LLVM's `MaxAnalysisRecursionDepth`
    if depth >= MAX_LOOKUP {
        return false;
    }
    let Value::Inst(i) = v else { return false };
    let inst = f.inst(*i);
    match &inst.op {
        Op::Phi { .. } => {
            // the depth past this phi's (`Depth++` before the operator's case), so that phis of
            // each other end
            let d = (depth + 1).max(MAX_LOOKUP - 1);
            inst.args.iter().all(|a| *a == *v || non_zero(f, a, d))
        }
        Op::Bin(BinOp::Add, flags) if flags.int.nuw => {
            non_zero(f, &inst.args[0], depth + 1) || non_zero(f, &inst.args[1], depth + 1)
        }
        Op::Bin(BinOp::Or, _) => {
            non_zero(f, &inst.args[0], depth + 1) || non_zero(f, &inst.args[1], depth + 1)
        }
        Op::Cast(CastOp::ZExt | CastOp::SExt, _) => non_zero(f, &inst.args[0], depth + 1),
        _ => matches!(f.value_type(v), Type::Int(_)) && super::known::known(f, v, depth).min() != 0,
    }
}

#[cfg(test)]
mod tests {
    use super::non_zero;
    use crate::ir::{InstId, Value, parse};

    /// Phis of each other (in a block no one reaches) end at the depth limit: not known non-zero.
    #[test]
    fn phis_of_each_other_end() {
        let src = "define void @f(i1 %c) {\nentry:\n  br label %b\n\na:\n  %0 = phi i1 [ true, %u ], [ %1, %b ]\n  br label %b\n\nb:\n  %1 = phi i1 [ %0, %a ], [ false, %entry ]\n  br i1 %c, label %a, label %e\n\nu:\n  br label %a\n\ne:\n  ret void\n}\n";
        let m = parse(src).unwrap();
        assert!(!non_zero(&m.functions[0], &Value::Inst(InstId(0)), 0));
    }
}
