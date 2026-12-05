//! `getelementptr` in `instcombine` (LLVM's `visitGetElementPtrInst`), the part of it there is:
//! indices made the pointer's index type, constant ones folded into an `i8` offset, an index
//! that is a multiplication made an `i8` offset (`shouldCanonicalizeGEPToPtrAdd`), trailing and
//! leading zero indices stripped, several non-zero indices split, one index over `T` made one
//! over `[sizeof(T) x i8]`, `nuw` from `nusw` and non-negative indices, an index that is an
//! `add` made two `getelementptr`s. Constant `getelementptr` expressions are made an `i8`
//! offset as LLVM's `ConstantFoldConstant` does ([`canonical`]).
//!
//! Not (yet): a `getelementptr` of a `getelementptr` or of a `phi` or `select`, exact
//! divisions as indices, `inbounds` inferred from dereferenceable bytes of a non-constant.

use alloc::boxed::Box;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use super::super::fold;
use super::{int_of, Act, Combiner};
use crate::codegen::{Layout, Shape};
use crate::ir::{
    BinOp, CastOp, ConstExpr, ConstKind, Constant, Flags, GepFlags, Inst, InstId, Module, Op, Type,
    Value, sign_extend,
};

/// `inbounds` takes `nusw` with it.
fn nusw(f: GepFlags) -> bool {
    f.inbounds || f.nusw
}

/// The type a `getelementptr` index after one into `t` steps over, and whether `t` is a struct
/// (LLVM's `gep_type_iterator`): `None` for an index into what is not an aggregate.
pub(super) fn step(layout: &Layout, t: &Type, idx: &Value) -> Option<(Type, bool)> {
    match layout.shape(t).ok()? {
        Shape::Struct(fields, _) => {
            let (_, k) = idx.as_const().and_then(fold::int)?;
            Some((fields.get(k as usize)?.clone(), true))
        }
        Shape::Array(_, e) | Shape::Vector(_, e) => Some((e, false)),
        _ => None,
    }
}

/// A constant index as a signed number.
fn index(c: &Constant) -> Option<i64> {
    let (w, v) = fold::int(c)?;
    Some(sign_extend(v, w) as i64)
}

/// LLVM's `getPointerDereferenceableBytes` of a constant pointer: a global variable's size.
fn dereferenceable(module: &Module, layout: &Layout, c: &Constant) -> u64 {
    match &c.kind {
        ConstKind::Global(g) => match module.global(g) {
            Some(g) if g.linkage.as_deref() != Some("extern_weak") => {
                layout.store_size(&g.ty).unwrap_or(0)
            }
            _ => 0,
        },
        _ => 0,
    }
}

/// A constant `getelementptr` expression as LLVM's `SymbolicallyEvaluateGEP` makes it: a
/// `getelementptr` of a constant one folded in, `inbounds` inferred for a global, `nuw` from
/// `nusw` and a non-negative offset, then an `i8` offset (none if `0`). `None` when it is
/// already that, or cannot be.
pub(in super::super) fn canonical(module: &Module, layout: &Layout, c: &Constant) -> Option<Constant> {
    let ConstKind::Expr(e) = &c.kind else {
        return None;
    };
    if let ConstExpr::Cast { op: CastOp::BitCast, v } = &**e {
        return vector_to_int(layout, v, &c.ty);
    }
    let ConstExpr::Gep {
        flags,
        elem,
        base,
        indices,
    } = &**e
    else {
        return None;
    };
    if matches!(c.ty, Type::Vector { .. }) {
        return None;
    }
    let w = layout.bits(&c.ty).ok()?;
    let ints: Vec<i64> = indices.iter().map(index).collect::<Option<_>>()?;
    let (mut off, _) = layout.offset(elem, &ints).ok()?;
    let (mut nw, mut ptr) = (*flags, base.clone());
    let mut overflow = false;
    while let ConstKind::Expr(e) = &ptr.kind
        && let ConstExpr::Gep {
            flags,
            elem,
            base,
            indices,
        } = &**e
    {
        let Some(ints) = indices.iter().map(index).collect::<Option<Vec<i64>>>() else {
            break;
        };
        nw.inbounds &= flags.inbounds;
        nw.nusw &= flags.nusw;
        nw.nuw &= flags.nuw;
        let (o, _) = layout.offset(elem, &ints).ok()?;
        let (s, o) = off.overflowing_add(o);
        off = s;
        overflow |= o;
        ptr = base.clone();
    }
    if nw.nusw && !nw.inbounds && overflow {
        nw.nusw = false;
    }
    if matches!(ptr.kind, ConstKind::Null | ConstKind::Zero)
        || matches!(&ptr.kind, ConstKind::Expr(e) if matches!(**e, ConstExpr::Cast { op: CastOp::IntToPtr, .. }))
    {
        return None;
    }
    if !nw.inbounds && off >= 0 {
        let deref = dereferenceable(module, layout, &ptr);
        if deref != 0 && off as u64 <= deref {
            nw.inbounds = true;
        }
    }
    if nusw(nw) && off >= 0 {
        nw.nuw = true;
    }
    let out = if off == 0 && ptr.ty == c.ty {
        ptr
    } else {
        let off = Constant::int(w, off as u128);
        Constant {
            ty: c.ty.clone(),
            kind: ConstKind::Expr(Box::new(ConstExpr::Gep {
                flags: nw,
                elem: Type::Int(8),
                base: ptr,
                indices: vec![off],
            })),
        }
    };
    (out != *c).then_some(out)
}

impl Combiner<'_> {
    /// LLVM's `CreateGEP` through the `InstSimplifyFolder`: the pointer when that is all it
    /// is, a constant of constants, else a new instruction.
    pub(super) fn build_gep(
        &mut self,
        elem: Type,
        ptr: Value,
        idx: Vec<Value>,
        flags: GepFlags,
        name: &str,
    ) -> Value {
        let ty = self.f.value_type(&ptr);
        if idx.is_empty()
            || idx.iter().all(|a| {
                a.as_const()
                    .and_then(fold::int)
                    .is_some_and(|(_, v)| v == 0)
            })
        {
            return ptr;
        }
        if let Some(base) = ptr.as_const()
            && !elem.is_scalable()
            && let Some(indices) = idx
                .iter()
                .map(|a| a.as_const().cloned())
                .collect::<Option<Vec<_>>>()
        {
            let c = Constant {
                ty,
                kind: ConstKind::Expr(Box::new(ConstExpr::Gep {
                    flags,
                    elem,
                    base: base.clone(),
                    indices,
                })),
            };
            return Value::Const(canonical(self.module, self.layout, &c).unwrap_or(c));
        }
        let mut args = vec![ptr];
        args.extend(idx);
        self.build(Op::Gep { elem, flags }, ty, args, name)
    }

    /// LLVM's `CreateSExt` / `CreateZExt` / `CreateTrunc` (a constant folded).
    pub(super) fn build_cast(&mut self, op: CastOp, flags: Flags, v: Value, ty: &Type) -> Value {
        if let Some(c) = v.as_const()
            && let Some(r) = fold::cast(op, c, ty)
        {
            return Value::Const(r);
        }
        self.build(Op::Cast(op, flags), ty.clone(), vec![v], "")
    }

    fn one_use(&self, v: &Value) -> Option<InstId> {
        match v {
            Value::Inst(d) if self.users[d.0 as usize].len() == 1 => Some(*d),
            _ => None,
        }
    }

    /// LLVM's `visitGetElementPtrInst`.
    pub(super) fn gep(&mut self, i: InstId) -> Act {
        if let Some(v) = super::simplify(&self.query(i), i) {
            return self.replace(i, v);
        }
        let inst = self.f.inst(i).clone();
        let Op::Gep { elem, flags } = inst.op.clone() else {
            return Act::Nothing;
        };
        let ptr = inst.args[0].clone();
        let idx = inst.args[1..].to_vec();
        let ty = inst.ty.clone();
        if matches!(ty, Type::Vector { .. })
            || idx
                .iter()
                .any(|a| !matches!(self.f.value_type(a), Type::Int(_)))
            || idx.is_empty()
        {
            return Act::Nothing;
        }
        let Ok(w) = self.layout.bits(&ty) else {
            return Act::Nothing;
        };
        let ity = Type::Int(w);
        let name = inst.name.clone().unwrap_or_default();
        // a constant of constants
        if let Some(base) = ptr.as_const()
            && !elem.is_scalable()
            && let Some(indices) = idx
                .iter()
                .map(|a| a.as_const().cloned())
                .collect::<Option<Vec<_>>>()
        {
            let c = Constant {
                ty: ty.clone(),
                kind: ConstKind::Expr(Box::new(ConstExpr::Gep {
                    flags,
                    elem: elem.clone(),
                    base: base.clone(),
                    indices,
                })),
            };
            return self.replace(
                i,
                Value::Const(canonical(self.module, self.layout, &c).unwrap_or(c)),
            );
        }
        // indices of the index type; over a type of no size, zero
        let mut made = false;
        let mut cur = (elem.clone(), false);
        for k in 0..idx.len() {
            // the first index steps over `elem`, the second into it, each next one into what
            // the one before picked
            if k == 1 {
                cur = (
                    elem.clone(),
                    matches!(self.layout.shape(&elem), Ok(Shape::Struct(..))),
                );
            } else if k > 1 {
                let Some(next) = step(self.layout, &cur.0, &idx[k - 1]) else {
                    return Act::Nothing;
                };
                cur = next;
            }
            if cur.1 {
                continue;
            }
            let a = self.f.inst(i).args[k + 1].clone();
            if self.layout.size(&cur.0).ok() == Some(0)
                && !a
                    .as_const()
                    .and_then(fold::int)
                    .is_some_and(|(_, v)| v == 0)
            {
                self.replace_operand(i, k + 1, Value::Const(Constant::int(w, 0)));
                made = true;
                continue;
            }
            let Type::Int(aw) = self.f.value_type(&a) else {
                continue;
            };
            if aw == w {
                continue;
            }
            self.at = i;
            let v = if aw < w {
                if flags.nuw && nusw(flags) {
                    let fl = Flags {
                        nneg: true,
                        ..Flags::default()
                    };
                    self.build_cast(CastOp::ZExt, fl, a, &ity)
                } else {
                    self.build_cast(CastOp::SExt, Flags::default(), a, &ity)
                }
            } else {
                let mut fl = Flags::default();
                fl.int.nuw = flags.nuw;
                fl.int.nsw = nusw(flags);
                self.build_cast(CastOp::Trunc, fl, a, &ity)
            };
            self.replace_operand(i, k + 1, v);
            made = true;
        }
        if made {
            return Act::Same;
        }
        self.at = i;
        let is_i8 = elem == Type::Int(8);
        // constant indices: an i8 offset
        if !is_i8
            && let Some(ints) = idx
                .iter()
                .map(|a| a.as_const().and_then(index))
                .collect::<Option<Vec<i64>>>()
            && let Ok((off, _)) = self.layout.offset(&elem, &ints)
        {
            let v = self.build_gep(
                Type::Int(8),
                ptr,
                vec![Value::Const(Constant::int(w, off as u128))],
                flags,
                "",
            );
            return self.replace(i, v);
        }
        // shouldCanonicalizeGEPToPtrAdd: an index that multiplies by a constant
        if !is_i8
            && idx.len() == 1
            && let Some(d) = self.one_use(&idx[0])
            && matches!(self.f.inst(d).op, Op::Bin(BinOp::Mul | BinOp::Shl, _))
            && super::int_of(&self.f.inst(d).args[1]).is_some()
            && let Ok(size) = self.layout.size(&elem)
        {
            let mut off = idx[0].clone();
            if size != 1 {
                let mut fl = Flags::default();
                fl.int.nuw = flags.nuw;
                fl.int.nsw = nusw(flags);
                off = self.build(
                    Op::Bin(BinOp::Mul, fl),
                    ity.clone(),
                    vec![off, Value::Const(Constant::int(w, u128::from(size)))],
                    &format!("{name}.idx"),
                );
            }
            let v = self.build_gep(Type::Int(8), ptr, vec![off], flags, "");
            return self.replace(i, v);
        }
        // trailing zero indices
        if idx
            .last()
            .and_then(|a| a.as_const())
            .and_then(fold::int)
            .is_some_and(|(_, v)| v == 0)
        {
            let v = self.build_gep(elem, ptr, idx[..idx.len() - 1].to_vec(), flags, "");
            return self.replace(i, v);
        }
        // leading zero indices
        if idx[0]
            .as_const()
            .and_then(fold::int)
            .is_some_and(|(_, v)| v == 0)
            && let Some((next, false)) = step(self.layout, &elem, &idx[1])
        {
            let v = self.build_gep(next, ptr, idx[1..].to_vec(), flags, "");
            return self.replace(i, v);
        }
        // several non-zero indices: split
        let mut seen = false;
        for k in 0..idx.len() {
            if k == 0
                && idx[0]
                    .as_const()
                    .and_then(fold::int)
                    .is_some_and(|(_, v)| v == 0)
            {
                continue;
            }
            if !seen {
                seen = true;
                continue;
            }
            let mut back_ty = elem.clone();
            for a in &idx[1..k] {
                let Some((t, _)) = step(self.layout, &back_ty, a) else {
                    return Act::Nothing;
                };
                back_ty = t;
            }
            let front = self.build_gep(
                elem.clone(),
                ptr.clone(),
                idx[..k].to_vec(),
                flags,
                &format!("{name}.split"),
            );
            let mut args = vec![front, Value::Const(Constant::int(w, 0))];
            args.extend(idx[k..].iter().cloned());
            return Act::New(Box::new(Inst {
                op: Op::Gep {
                    elem: back_ty,
                    flags,
                },
                ty,
                args,
                name: None,
            }));
        }
        // gep T to gep [sizeof(T) x i8]
        let mut elem = elem;
        let canonical_ty = |t: &Type| match t {
            Type::Array(_, e) => **e == Type::Int(8),
            t => *t == Type::Int(8),
        };
        if idx.len() == 1
            && !canonical_ty(&elem)
            && let Ok(size) = self.layout.size(&elem)
        {
            elem = if size == 1 {
                Type::Int(8)
            } else {
                Type::Array(size, Box::new(Type::Int(8)))
            };
            self.f.inst_mut(i).op = Op::Gep {
                elem: elem.clone(),
                flags,
            };
            self.changed = true;
        }
        if let Value::Inst(src) = ptr
            && matches!(self.f.inst(src).op, Op::Gep { .. })
            && let Some(a) = self.gep_of_gep(i, src, w)
        {
            return a;
        }
        // an exact division or shift as the index: the element's size folded into it, an i8
        // step (gep T* X, V / sizeof(T) -> gep i8* X, V)
        if idx.len() == 1
            && self.f.value_type(&idx[0]) == ity
            && let Ok(size) = self.layout.size(&elem)
            && size > 1
            && let Some((op, fl, d)) = self.bin_of(&idx[0])
            && fl.int.exact
            && let Some((_, c)) = int_of(&self.arg(d, 1))
        {
            let v = self.arg(d, 0);
            let tz = u128::from(size.trailing_zeros());
            let pow2 = size.is_power_of_two();
            let size = u128::from(size);
            let whole = match op {
                BinOp::LShr | BinOp::AShr => pow2 && c == tz,
                BinOp::UDiv | BinOp::SDiv => c == size,
                _ => false,
            };
            let step = |a: Value| {
                Act::New(Box::new(Inst { op: Op::Gep { elem: Type::Int(8), flags }, ty: ty.clone(), args: vec![ptr.clone(), a], name: None }))
            };
            if whole {
                return step(v);
            }
            let new_c = match op {
                BinOp::LShr | BinOp::AShr if pow2 && c >= tz => Some(c - tz),
                BinOp::UDiv if c % size == 0 => Some(c / size),
                BinOp::SDiv => {
                    let sc = crate::ir::sign_extend(c, w);
                    let q = sc / size as i128;
                    (sc % size as i128 == 0 && q != -1).then_some(q as u128)
                }
                _ => None,
            };
            if let Some(nc) = new_c
                && self.users[d.0 as usize].len() == 1
            {
                let mut ef = Flags::default();
                ef.int.exact = true;
                self.at = i;
                let n = self.build(Op::Bin(op, ef), ity.clone(), vec![v, Value::Const(Constant::int(w, nc))], "");
                return step(n);
            }
        }
        // nusw and non-negative indices: nuw
        if nusw(flags) && !flags.nuw && idx.iter().all(|a| self.known(a).sign_bit_zero()) {
            self.f.inst_mut(i).op = Op::Gep {
                elem,
                flags: GepFlags { nuw: true, ..flags },
            };
            return Act::Same;
        }
        if idx.len() == 1 {
            let keep = |nuw: bool| {
                if flags.nuw && nuw {
                    flags
                } else {
                    GepFlags::default()
                }
            };
            // gep p, x + y: gep (gep p, x), y
            if let Some(d) = self.one_use(&idx[0])
                && let Some(nuw) = match self.f.inst(d).op {
                    Op::Bin(BinOp::Add, fl) => Some(fl.int.nuw),
                    Op::Bin(BinOp::Or, fl) if fl.int.disjoint => Some(true),
                    _ => None,
                }
            {
                let [x, y] = [self.arg(d, 0), self.arg(d, 1)];
                let nw = keep(nuw);
                let p = self.build_gep(elem.clone(), ptr, vec![x], nw, "");
                let v = self.build_gep(elem, p, vec![y], nw, "");
                return self.replace(i, v);
            }
            // gep p, sext (x +nsw c): gep (gep p, sext x), sext c
            if let Some(d) = self.one_use(&idx[0])
                && let Op::Cast(op @ (CastOp::SExt | CastOp::ZExt), cf) = self.f.inst(d).op
                && (op == CastOp::SExt || cf.nneg)
                && let Some(a) = self.one_use(&self.arg(d, 0))
                && let Some(add_nuw) = match self.f.inst(a).op {
                    Op::Bin(BinOp::Add, fl) if fl.int.nsw => Some(fl.int.nuw),
                    Op::Bin(BinOp::Or, fl) if fl.int.disjoint => Some(true),
                    _ => None,
                }
                && let c @ Value::Const(_) = self.arg(a, 1)
                && super::int_of(&c).is_some()
            {
                let x = self.arg(a, 0);
                let nw = keep(op == CastOp::ZExt && add_nuw);
                let sx = self.build_cast(CastOp::SExt, Flags::default(), x, &ity);
                let p = self.build_gep(elem.clone(), ptr, vec![sx], nw, "");
                let sc = self.build_cast(CastOp::SExt, Flags::default(), c, &ity);
                let v = self.build_gep(elem, p, vec![sc], nw, "");
                return self.replace(i, v);
            }
        }
        Act::Nothing
    }
}

/// `FoldBitCast` with the data layout, of a vector of integers or floats to an integer: the
/// elements' bits side by side, the first at the low end on a little-endian target.
fn vector_to_int(layout: &Layout, v: &Constant, ty: &Type) -> Option<Constant> {
    let Type::Int(w) = *ty else { return None };
    let Type::Vector { len, scalable: false, elem } = &v.ty else { return None };
    let ew = layout.bits(elem).ok()?;
    if w > 128 || ew * len != w {
        return None;
    }
    let bits = |e: &Constant| match e.kind {
        ConstKind::Int(x) | ConstKind::Float(x) => Some(x),
        ConstKind::Zero => Some(0),
        _ => None,
    };
    let elems: Vec<u128> = match &v.kind {
        ConstKind::Aggregate(es) => es.iter().map(bits).collect::<Option<_>>()?,
        ConstKind::Splat(e) => vec![bits(e)?; *len as usize],
        ConstKind::Zero => vec![0; *len as usize],
        _ => return None,
    };
    let mut out: u128 = 0;
    for (k, x) in elems.iter().enumerate() {
        let k = if layout.big_endian() { elems.len() - 1 - k } else { k };
        out |= crate::ir::truncate(*x, ew) << (k as u32 * ew);
    }
    Some(Constant::int(w, out))
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn exact_index_and_negated_power_of_two_mul() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/gepindex.ll"), include_str!("../../../tests/opt/instcombine/gepindex.expected.ll"));
    }

    #[test]
    fn vector_constants_bitcast_to_integers() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/vecbits.ll"), include_str!("../../../tests/opt/instcombine/vecbits.expected.ll"));
    }
}
