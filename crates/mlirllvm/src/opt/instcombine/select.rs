//! `select` in `instcombine` (LLVM's `visitSelectInst`), the part of it there is: a `select` of
//! an integer compare's operands made a min / max intrinsic (`canonicalizeSPF` with
//! `matchSelectPattern`'s plain flavors); one of a floating-point compare's operands by an
//! unordered compare made one by the ordered inverse; one of two casts alike the cast of a
//! `select` (`foldSelectOpOp`); a floating-point min / max through a cast made one with the
//! cast after it. Also the `and` of a bool extended made a `select` (`visitAnd`).
//!
//! `abs` / `nabs` made `llvm.abs` (`SPF_ABS`, `SPF_NABS`).
//!
//! Not (yet): clamps, min / max of `not`s or of signed compares against constants,
//! `minnum` / `maxnum` of `nnan nsz` selects, and the other `select` folds.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;

use super::super::fold::{self, same};
use super::{Act, Combiner, int_of, int_width, konst_of, ones, splat_of};
use crate::ir::{
    BinOp, Call, CastOp, ConstKind, Constant, FPred, Flags, FunctionType, IPred, Inst, InstId, Op,
    Type,
    Value,
};

/// A floating-point min / max `select` (LLVM's `SelectPatternResult`): of `l` and `r` (the
/// compare's operands, a 0.0 as the select's), the greater if `max`, the compare ordered or
/// not, through `cast`.
pub(super) struct FpPattern {
    pub(super) l: Value,
    pub(super) r: Value,
    pub(super) max: bool,
    ordered: bool,
    cast: Option<CastOp>,
}

/// Whether two values are the same (constants by their values).
fn eqv(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Const(x), Value::Const(y)) => {
            same(x, y)
                || matches!((fold::float(x), fold::float(y)), (Some(p), Some(q)) if x.ty == y.ty && p.to_bits() == q.to_bits())
        }
        _ => a == b,
    }
}

/// A min / max flavor (LLVM's `SelectPatternFlavor`), as its intrinsic's name.
fn flavor(pred: IPred) -> Option<&'static str> {
    Some(match pred {
        IPred::Sgt | IPred::Sge => "smax",
        IPred::Slt | IPred::Sle => "smin",
        IPred::Ugt | IPred::Uge => "umax",
        IPred::Ult | IPred::Ule => "umin",
        _ => return None,
    })
}

/// LLVM's intrinsic name suffix of a type (`i32`, `v4i32`).
fn suffix(t: &Type) -> Option<String> {
    Some(match t {
        Type::Int(w) => format!("i{w}"),
        Type::Vector {
            len,
            scalable: false,
            elem,
        } => format!("v{len}{}", suffix(elem)?),
        _ => return None,
    })
}

/// The type of a compare of `ty`'s: `i1`, or a vector of as many `i1`.
pub(super) fn bool_of(ty: &Type) -> Type {
    match ty {
        Type::Vector { len, scalable, .. } => Type::Vector { len: *len, scalable: *scalable, elem: alloc::boxed::Box::new(Type::I1) },
        _ => Type::I1,
    }
}

impl Combiner<'_> {
    /// `visitAnd`'s `(-(X & 1)) & Y` as `(-(X & 1)) == 0 ? 0 : Y` (the negation of one use).
    pub(super) fn and_neg_bit(&mut self, i: InstId) -> Option<Act> {
        let ty = self.f.inst(i).ty.clone();
        int_width(&ty)?;
        let (x, y) = (self.arg(i, 0), self.arg(i, 1));
        for (neg, other) in [(&x, &y), (&y, &x)] {
            let Some(n) = neg.as_inst() else { continue };
            if self.users[n.0 as usize].len() != 1
                || !matches!(self.f.inst(n).op, Op::Bin(BinOp::Sub, _))
                || splat_of(&self.arg(n, 0)).is_none_or(|(_, c)| c != 0)
            {
                continue;
            }
            let Some(a) = self.arg(n, 1).as_inst() else { continue };
            if !matches!(self.f.inst(a).op, Op::Bin(BinOp::And, _))
                || splat_of(&self.arg(a, 1)).is_none_or(|(_, c)| c != 1)
            {
                continue;
            }
            let zero = konst_of(&ty, 0);
            let cmp = self.build(Op::ICmp(IPred::Eq, false), bool_of(&ty), vec![neg.clone(), zero.clone()], "");
            return Some(Act::New(Box::new(Inst {
                op: Op::Select(Default::default()),
                ty,
                args: vec![cmp, zero, other.clone()],
                name: None,
            })));
        }
        None
    }

    /// `visitAnd`'s `and` of a bool extended, either way round: `sext(A) & B` is
    /// `A ? B : 0`, `~sext(A) & B` is `A ? 0 : B`, `zext(A) & B` (the `zext` of one use)
    /// `A ? (B & 1) : 0`.
    pub(super) fn and_bool(&mut self, i: InstId) -> Option<Act> {
        let ty = self.f.inst(i).ty.clone();
        int_width(&ty)?;
        let zero = konst_of(&ty, 0);
        let ext = |s: &Self, v: &Value, op: CastOp| {
            let d = v.as_inst()?;
            match s.f.inst(d).op {
                Op::Cast(o, _) if o == op && int_width(&s.f.value_type(&s.arg(d, 0))) == Some(1) => {
                    Some((d, s.arg(d, 0)))
                }
                _ => None,
            }
        };
        let select = |a: Value, t: Value, e: Value| {
            Act::New(Box::new(Inst {
                op: Op::Select(Default::default()),
                ty: ty.clone(),
                args: vec![a, t, e],
                name: None,
            }))
        };
        let (x, y) = (self.arg(i, 0), self.arg(i, 1));
        for (v, b) in [(&x, &y), (&y, &x)] {
            if let Some((_, a)) = ext(self, v, CastOp::SExt) {
                return Some(select(a, b.clone(), zero));
            }
        }
        for (v, b) in [(&x, &y), (&y, &x)] {
            if let Some(n) = v.as_inst()
                && let Op::Bin(BinOp::Xor, _) = self.f.inst(n).op
                && splat_of(&self.arg(n, 1)).is_some_and(|(nw, c)| c == ones(nw))
                && let Some((_, a)) = ext(self, &self.arg(n, 0), CastOp::SExt)
            {
                return Some(select(a, zero, b.clone()));
            }
        }
        for (v, b) in [(&x, &y), (&y, &x)] {
            if let Some((d, a)) = ext(self, v, CastOp::ZExt)
                && self.users[d.0 as usize].len() == 1
            {
                let masked = self.build(Op::Bin(BinOp::And, Flags::default()), ty.clone(), vec![b.clone(), konst_of(&ty, 1)], "");
                return Some(select(a, masked, zero));
            }
        }
        None
    }

    /// `visitSelectInst`'s select of a floating-point compare's operands by an unordered
    /// compare of one use: by the inverse, ordered compare, the operands swapped.
    fn fp_ordered(&mut self, i: InstId) -> Option<Act> {
        let (c, t, e) = (self.arg(i, 0), self.arg(i, 1), self.arg(i, 2));
        let ci = c.as_inst()?;
        let Op::FCmp(pred, fmf) = self.f.inst(ci).op else {
            return None;
        };
        let (c0, c1) = (self.arg(ci, 0), self.arg(ci, 1));
        if !((c0 == t && c1 == e) || (c0 == e && c1 == t)) || self.users[ci.0 as usize].len() != 1 {
            return None;
        }
        let inv = match pred {
            FPred::Uno => FPred::Ord,
            FPred::Ueq => FPred::One,
            FPred::Ugt => FPred::Ole,
            FPred::Uge => FPred::Olt,
            FPred::Ult => FPred::Oge,
            FPred::Ule => FPred::Ogt,
            FPred::Une => FPred::Oeq,
            _ => return None,
        };
        let Op::Select(mut sf) = self.f.inst(i).op else {
            return None;
        };
        sf.nnan |= fmf.nnan;
        sf.ninf |= fmf.ninf;
        let ty = self.f.inst(i).ty.clone();
        self.at = i;
        let name = format!("{}.inv", self.f.inst(ci).name.clone().unwrap_or_default());
        let cty = bool_of(&self.f.value_type(&c0));
        let cmp = self.build(Op::FCmp(inv, fmf), cty, vec![c0, c1], &name);
        let sel = self.build(Op::Select(sf), ty, vec![cmp, e, t], "");
        Some(self.replace(i, sel))
    }

    /// LLVM's `foldSelectOpOp` of two casts of one kind from one type, each of one use: the
    /// cast of a `select` of their operands.
    fn select_casts(&mut self, i: InstId) -> Option<Act> {
        let (c, t, e) = (self.arg(i, 0), self.arg(i, 1), self.arg(i, 2));
        let (ti, ei) = (t.as_inst()?, e.as_inst()?);
        let (Op::Cast(op, _), Op::Cast(op2, _)) = (&self.f.inst(ti).op, &self.f.inst(ei).op) else {
            return None;
        };
        let op = *op;
        if op != *op2 {
            return None;
        }
        let (x, y) = (self.arg(ti, 0), self.arg(ei, 0));
        let src = self.f.value_type(&x);
        if self.f.value_type(&y) != src {
            return None;
        }
        let one_use = self.users[ti.0 as usize].len() == 1 && self.users[ei.0 as usize].len() == 1;
        match self.f.value_type(&c) {
            Type::Vector { len, scalable, .. } => {
                if !matches!(&src, Type::Vector { len: l, scalable: s, .. } if *l == len && *s == scalable)
                    || (op != CastOp::BitCast && !one_use)
                {
                    return None;
                }
            }
            _ if !one_use => return None,
            _ => {}
        }
        let ty = self.f.inst(i).ty.clone();
        self.at = i;
        let name = format!("{}.v", self.f.inst(i).name.clone().unwrap_or_default());
        let sel = self.build(Op::Select(Default::default()), src, vec![c, x, y], &name);
        Some(Act::New(Box::new(Inst {
            op: Op::Cast(op, Flags::default()),
            ty,
            args: vec![sel],
            name: None,
        })))
    }

    /// The value of cast `v` (a constant or another cast) is, as one before the cast `op` from
    /// `src` (LLVM's `lookThroughCast`, of a floating-point compare): `None` if not that.
    fn look_through_cast(&self, v: &Value, other: &Value) -> Option<(CastOp, Value)> {
        let d = v.as_inst()?;
        let Op::Cast(op, _) = self.f.inst(d).op else {
            return None;
        };
        let src = self.f.value_type(&self.arg(d, 0));
        if let Some(o) = other.as_inst() {
            return match self.f.inst(o).op {
                Op::Cast(op2, _) if op2 == op && self.f.value_type(&self.arg(o, 0)) == src => {
                    Some((op, self.arg(o, 0)))
                }
                _ => None,
            };
        }
        // lookThroughCastConst: the constant cast back, if that loses nothing
        let c = other.as_const()?;
        let back = match op {
            CastOp::FPTrunc => CastOp::FPExt,
            CastOp::FPExt => CastOp::FPTrunc,
            CastOp::FPToUI => CastOp::UIToFP,
            CastOp::FPToSI => CastOp::SIToFP,
            CastOp::UIToFP => CastOp::FPToUI,
            CastOp::SIToFP => CastOp::FPToSI,
            _ => return None,
        };
        let to = fold::cast(back, c, &src)?;
        if fold::cast(op, &to, &c.ty).is_some_and(|x| !same(&x, c)) {
            return None;
        }
        Some((op, Value::Const(to)))
    }

    /// LLVM's `matchSelectPattern` of `select` `i` of a floating-point compare, its min / max
    /// flavors, looking through a cast if `casts`: not (yet) clamps (`matchFastFloatClamp`).
    pub(super) fn fp_pattern(&self, i: InstId, casts: bool) -> Option<FpPattern> {
        let (c, t, e) = (self.arg(i, 0), self.arg(i, 1), self.arg(i, 2));
        let ci = c.as_inst()?;
        let Op::FCmp(pred, cmp_fmf) = self.f.inst(ci).op else {
            return None;
        };
        let Op::Select(mut fmf) = self.f.inst(i).op else {
            return None;
        };
        fmf.nnan |= cmp_fmf.nnan;
        if matches!(pred, FPred::Oeq | FPred::One | FPred::Ueq | FPred::Une) {
            return None;
        }
        let ty = self.f.inst(i).ty.clone();
        let (cl, cr) = (self.arg(ci, 0), self.arg(ci, 1));
        let source = |s: &Self, v: &Value| s.arg(v.as_inst().expect("a cast"), 0);
        let (tv, fv, cast) = if casts && self.f.value_type(&cl) != ty {
            if let Some((op, x)) = self.look_through_cast(&t, &e) {
                (source(self, &t), x, Some(op))
            } else if let Some((op, x)) = self.look_through_cast(&e, &t) {
                (x, source(self, &e), Some(op))
            } else {
                (t.clone(), e.clone(), None)
            }
        } else {
            (t.clone(), e.clone(), None)
        };
        if matches!(cast, Some(CastOp::FPToSI | CastOp::FPToUI)) {
            // no integer is -0.0
            fmf.nsz = true;
        }
        // a 0.0 the select gives stands for the compare's
        let zero = |v: &Value| v.as_const().and_then(fold::float).is_some_and(|x| x == 0.0);
        let out_zero = if zero(&tv) && !zero(&fv) {
            Some(tv.clone())
        } else if zero(&fv) && !zero(&tv) {
            Some(fv.clone())
        } else {
            None
        };
        let (mut l, mut r) = (cl, cr);
        let mut mismatched = false;
        if let Some(z) = &out_zero {
            if zero(&l) && !eqv(&l, z) {
                mismatched = true;
                l = z.clone();
            }
            if zero(&r) && !eqv(&r, z) {
                mismatched = true;
                r = z.clone();
            }
        }
        let non_zero = |v: &Value| v.as_const().and_then(fold::float).is_some_and(|x| x != 0.0);
        let strict = matches!(pred, FPred::Ogt | FPred::Olt | FPred::Ugt | FPred::Ult);
        if (!strict || mismatched) && !fmf.nsz && !non_zero(&l) && !non_zero(&r) {
            return None;
        }
        let non_nan = |v: &Value| fmf.nnan || v.as_const().and_then(fold::float).is_some_and(|x| !x.is_nan());
        // a NaN given back or not, but by neither: not a min / max
        if !non_nan(&l) && !non_nan(&r) {
            return None;
        }
        let mut ordered = matches!(pred, FPred::Ogt | FPred::Oge | FPred::Olt | FPred::Ole);
        // the compare's operands swapped to match, LHS and RHS as they were
        let mut p = pred;
        let (mut pl, mut pr) = (l.clone(), r.clone());
        if eqv(&tv, &pr) && eqv(&fv, &pl) {
            core::mem::swap(&mut pl, &mut pr);
            p = super::super::earlycse::fswapped(p);
            ordered = !ordered;
        }
        if !(eqv(&tv, &pl) && eqv(&fv, &pr)) {
            return None;
        }
        let max = match p {
            FPred::Ugt | FPred::Uge | FPred::Ogt | FPred::Oge => true,
            FPred::Ult | FPred::Ule | FPred::Olt | FPred::Ole => false,
            _ => return None,
        };
        Some(FpPattern { l, r, max, ordered, cast })
    }

    /// `visitSelectInst`'s floating-point min / max ([`Combiner::fp_pattern`]) made of the
    /// compare's operands when it is not already: the cast after the `select`, the compare as
    /// `getMinMaxPred` has it.
    fn fp_min_max(&mut self, i: InstId) -> Option<Act> {
        let FpPattern { l, r, max, ordered, cast } = self.fp_pattern(i, true)?;
        let ci = self.arg(i, 0).as_inst()?;
        let Op::FCmp(_, fmf) = self.f.inst(ci).op else {
            return None;
        };
        let (cl, cr) = (self.arg(ci, 0), self.arg(ci, 1));
        // canonicalized already: no cast, the compare's operands the select's
        if cast.is_none() && (eqv(&cl, &l) || eqv(&cl, &r)) && (eqv(&cr, &l) || eqv(&cr, &r)) {
            return None;
        }
        let mp = match (max, ordered) {
            (true, true) => FPred::Ogt,
            (true, false) => FPred::Ugt,
            (false, true) => FPred::Olt,
            (false, false) => FPred::Ult,
        };
        self.at = i;
        let ty = self.f.inst(i).ty.clone();
        let lt = self.f.value_type(&l);
        let cmp = self.build(Op::FCmp(mp, fmf), bool_of(&lt), vec![l.clone(), r.clone()], "");
        let name = self.f.inst(i).name.clone().unwrap_or_default();
        let sel = self.build(Op::Select(Default::default()), lt, vec![cmp, l, r], &name);
        let v = match cast {
            Some(op) => self.build(Op::Cast(op, Flags::default()), ty, vec![sel], ""),
            None => sel,
        };
        Some(self.replace(i, v))
    }

    /// LLVM's `isKnownNegation` (not needing `nsw`).
    fn negation(&self, x: &Value, y: &Value) -> bool {
        if self.neg_of(x).is_some_and(|v| v == *y) || self.neg_of(y).is_some_and(|v| v == *x) {
            return true;
        }
        matches!((self.bin_of(x), self.bin_of(y)), (Some((BinOp::Sub, _, a)), Some((BinOp::Sub, _, b)))
            if self.arg(a, 0) == self.arg(b, 1) && self.arg(a, 1) == self.arg(b, 0))
    }

    /// `canonicalizeSPF` of `matchSelectPattern`'s `SPF_ABS` / `SPF_NABS`: `select` `i` of
    /// compare `ci` (`pred`) made `llvm.abs`, negated for the latter.
    fn abs(&mut self, i: InstId, ci: InstId, pred: IPred) -> Option<Act> {
        let (t, e) = (self.arg(i, 1), self.arg(i, 2));
        let (cl, cr) = (self.arg(ci, 0), self.arg(ci, 1));
        if !self.negation(&t, &e) {
            return None;
        }
        // the compare's LHS, or it sign-extended
        let is_cl = |s: &Self, v: &Value| {
            *v == cl || matches!(v, Value::Inst(d) if matches!(s.f.inst(*d).op, Op::Cast(CastOp::SExt, _)) && s.arg(*d, 0) == cl)
        };
        let c = int_of(&cr).map(|(w, v)| (v, ones(w)));
        let zero_or_ones = c.is_some_and(|(v, m)| v == 0 || v == m);
        let zero_or_one = c.is_some_and(|(v, _)| v <= 1);
        let (mut l, mut r, abs) = if is_cl(self, &t) {
            let abs = match pred {
                IPred::Sgt if zero_or_ones => true,
                IPred::Sge if zero_or_one => true,
                IPred::Slt if zero_or_one => false,
                _ => return None,
            };
            (t.clone(), e.clone(), abs)
        } else if is_cl(self, &e) {
            let abs = match pred {
                IPred::Sgt if zero_or_ones => false,
                IPred::Slt if zero_or_one => true,
                _ => return None,
            };
            (e.clone(), t.clone(), abs)
        } else {
            return None;
        };
        // the negated value is always RHS
        if self.neg_of(&cl).is_some_and(|v| v == r) {
            core::mem::swap(&mut l, &mut r);
        }
        let one_use = |s: &Self, v: &Value| matches!(v, Value::Inst(d) if s.users[d.0 as usize].len() == 1);
        if self.users[ci.0 as usize].len() != 1 && !one_use(self, &r) {
            return None;
        }
        let ty = self.f.inst(i).ty.clone();
        let sfx = suffix(&ty)?;
        let poison = abs && self.neg_of(&r).is_some_and(|v| v == l) && self.bin_of(&r).is_some_and(|(_, fl, _)| fl.int.nsw);
        let name = format!("llvm.abs.{sfx}");
        let fty = Type::Function(Box::new(FunctionType {
            ret: ty.clone(),
            params: vec![ty.clone(), Type::Int(1)],
            vararg: false,
        }));
        self.declare(&name, &fty);
        let callee = Value::Const(Constant {
            ty: Type::Ptr(0),
            kind: ConstKind::Global(name),
        });
        self.at = i;
        let call = Inst {
            op: Op::Call(Call { fty, ..Call::default() }),
            ty: ty.clone(),
            args: vec![callee, l, Value::Const(Constant::int(1, u128::from(poison)))],
            name: None,
        };
        let n = self.insert(call, i);
        self.add(n);
        if abs {
            return Some(self.replace(i, Value::Inst(n)));
        }
        let zero = Value::Const(match ty {
            Type::Int(w) => Constant::int(w, 0),
            _ => Constant::zero(ty.clone()),
        });
        let neg = self.build(Op::Bin(BinOp::Sub, Flags::default()), ty, vec![zero, Value::Inst(n)], "");
        Some(self.replace(i, neg))
    }

    /// LLVM's `tryToReuseConstantFromSelectInComparison`: `select (X pred C0), ..` where the
    /// constant of the predicate of the other strictness (`X <s C0` as `X <=s C0-1`) is one of
    /// the values selected: the compare as `X swapped(pred) C1` (`<name>.inv`), the values
    /// swapped.
    fn reuse_constant(&mut self, i: InstId, ci: InstId, pred: IPred) -> Option<Act> {
        if self.users[ci.0 as usize].len() != 1 || !matches!(pred, IPred::Slt | IPred::Sgt | IPred::Ult | IPred::Ugt) {
            return None;
        }
        let x = self.arg(ci, 0);
        let (w, c0) = int_of(&self.arg(ci, 1))?;
        if self.f.inst(i).ty != Type::Int(w) {
            return None;
        }
        // ult of an add of a constant is canonical (foldICmpAddConstant)
        if pred == IPred::Ult && self.bin_of(&x).is_some_and(|(op, _, d)| op == BinOp::Add && int_of(&self.arg(d, 1)).is_some()) {
            return None;
        }
        let (t, e) = (int_of(&self.arg(i, 1)).map(|x| x.1), int_of(&self.arg(i, 2)).map(|x| x.1));
        if t.is_none() && e.is_none() || t == Some(c0) || e == Some(c0) {
            return None;
        }
        let smin = 1u128 << (w - 1);
        let c1 = match pred {
            IPred::Slt if c0 != smin => c0.wrapping_sub(1),
            IPred::Ult if c0 != 0 => c0 - 1,
            IPred::Sgt if c0 != smin - 1 => c0 + 1,
            IPred::Ugt if c0 != super::ones(w) => c0 + 1,
            _ => return None,
        } & super::ones(w);
        if t != Some(c1) && e != Some(c1) {
            return None;
        }
        self.at = i;
        let name = format!("{}.inv", self.f.inst(ci).name.clone().unwrap_or_default());
        let cmp = self.build(Op::ICmp(pred.swapped(), false), Type::I1, vec![x, Value::Const(Constant::int(w, c1))], &name);
        self.replace_operand(i, 0, cmp);
        self.f.inst_mut(i).args.swap(1, 2);
        Some(Act::Same)
    }

    /// LLVM's `foldSelectOfBools`, the part there is: `select C, true, F` as `or C, F` and
    /// `select C, T, false` as `and C, T` where the other value is poison only when the condition
    /// is (`impliesPoison`).
    fn select_of_bools(&mut self, i: InstId) -> Option<Act> {
        let (c, t, e) = (self.arg(i, 0), self.arg(i, 1), self.arg(i, 2));
        let ty = self.f.inst(i).ty.clone();
        if ty.scalar() != &Type::I1 || c.as_const().is_some() || self.f.value_type(&c) != ty {
            return None;
        }
        let value = |v: &Value| match v.as_const() {
            Some(k) => match &k.kind {
                crate::ir::ConstKind::Splat(e) => int_of(&Value::Const((**e).clone())).map(|x| x.1),
                _ => int_of(v).map(|x| x.1),
            },
            None => None,
        };
        let new = |op: BinOp, b: Value| Some(Act::New(Box::new(Inst { op: Op::Bin(op, Flags::default()), ty: ty.clone(), args: vec![c.clone(), b], name: None })));
        if value(&t) == Some(1) && super::super::poison::implies_poison(self.f, &e, &c) {
            return new(BinOp::Or, e);
        }
        if value(&e) == Some(0) && super::super::poison::implies_poison(self.f, &t, &c) {
            return new(BinOp::And, t);
        }
        None
    }

    /// LLVM's `visitSelectInst`.
    pub(super) fn select(&mut self, i: InstId) -> Act {
        if let Some(v) = super::simplify(&self.query(i), i) {
            return self.replace(i, v);
        }
        if let Some(a) = self.select_of_bools(i) {
            return a;
        }
        if let Some(a) = self.fp_ordered(i) {
            return a;
        }
        if let Some(a) = self.select_casts(i) {
            return a;
        }
        if let Some(a) = self.fp_min_max(i) {
            return a;
        }
        let (c, t, e) = (self.arg(i, 0), self.arg(i, 1), self.arg(i, 2));
        // select (not C), T, F -> select C, F, T (not of a logical and / or)
        if let Some((BinOp::Xor, _, d)) = self.bin_of(&c)
            && int_of(&self.arg(d, 1)).is_some_and(|(w, k)| k == super::ones(w))
            && !self.logical(i)
        {
            let x = self.arg(d, 0);
            self.replace_operand(i, 0, x);
            self.f.inst_mut(i).args.swap(1, 2);
            return Act::Same;
        }
        let ty = self.f.inst(i).ty.clone();
        let Value::Inst(ci) = c else {
            return Act::Nothing;
        };
        let Op::ICmp(pred, _) = self.f.inst(ci).op else {
            return Act::Nothing;
        };
        // canonicalizeSPF: TrueVal of an integer type
        let elem_int = match &ty {
            Type::Int(_) => true,
            Type::Vector { elem, .. } => matches!(**elem, Type::Int(_)),
            _ => false,
        };
        if !elem_int {
            return Act::Nothing;
        }
        if let Some(a) = self.abs(i, ci, pred) {
            return a;
        }
        // matchSelectPattern: LHS and RHS the compare's operands as they were
        let (l, r) = (self.arg(ci, 0), self.arg(ci, 1));
        let p = if t == r && e == l {
            pred.swapped()
        } else if t == l && e == r {
            pred
        } else {
            return self.reuse_constant(i, ci, pred).unwrap_or(Act::Nothing);
        };
        let Some(kind) = flavor(p) else {
            return Act::Nothing;
        };
        let Some(sfx) = suffix(&ty) else {
            return Act::Nothing;
        };
        // CreateBinaryIntrinsic through the InstSimplifyFolder: of one value twice, that
        if l == r {
            return self.replace(i, l);
        }
        if let (Some(x), Some(y)) = (
            l.as_const().and_then(fold::int),
            r.as_const().and_then(fold::int),
        ) {
            let (w, a, b) = (x.0, x.1, y.1);
            let (sa, sb) = (crate::ir::sign_extend(a, w), crate::ir::sign_extend(b, w));
            let pick_a = match kind {
                "smax" => sa >= sb,
                "smin" => sa <= sb,
                "umax" => a >= b,
                _ => a <= b,
            };
            return self.replace(
                i,
                Value::Const(Constant::int(w, if pick_a { a } else { b })),
            );
        }
        let name = format!("llvm.{kind}.{sfx}");
        let fty = Type::Function(Box::new(FunctionType {
            ret: ty.clone(),
            params: vec![ty.clone(), ty.clone()],
            vararg: false,
        }));
        self.declare(&name, &fty);
        let callee = Value::Const(Constant {
            ty: Type::Ptr(0),
            kind: ConstKind::Global(name),
        });
        self.at = i;
        let call = Inst {
            op: Op::Call(Call {
                fty,
                ..Call::default()
            }),
            ty,
            args: vec![callee, l, r],
            name: None,
        };
        let n = self.insert(call, i);
        self.add(n);
        self.replace(i, Value::Inst(n))
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn abs() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/abs.ll"), include_str!("../../../tests/opt/instcombine/abs.expected.ll"));
    }
}
