use crate::{ops, patterns};
use mlirformat::arith::CmpFPredicate as P;
use mlirformat::{Attribute, FloatKind, Type};
use mlirformat::complex;
use mlirformat::arith;

use crate::FromOp;
use crate::{ConversionRewriter, Fmf, OpId, ValueId};
use mlirformat::{ApFloat, Const, Scalar};
use mlirformat::llvm;

/// A boxed op struct
pub type BoxedOp<'a> = alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>;

/// The float arithmetic [`Cx`] builds
#[derive(Clone, Copy)]
pub enum FloatOp {
    Add,
    Sub,
    Mul,
    Div,
    Neg,
    Maximum,
    Minimum,
    Pow,
    Fma,
    CopySign,
    Atan2,
    Abs,
    Cos,
    Sin,
    Exp,
    Expm1,
    Log,
    Log1p,
    Sqrt,
    Rsqrt,
}

/// The bitwise ops [`Cx`] builds on `i1`s
#[derive(Clone, Copy)]
pub enum BitOp {
    And,
    Or,
    Xor,
}

/// What [`Cx`] builds its scalar arithmetic as: arith / math ([`ComplexFlavor::ARITH`]), or another dialect's ops
/// (complex-to-llvm builds llvm's, in mlirllvm).
#[derive(Clone, Copy)]
pub struct ComplexFlavor {
    /// A float op of the operands, as a value of the type
    pub float: for<'a> fn(FloatOp, &[ValueId], Fmf, Type<'a>) -> BoxedOp<'a>,
    /// A constant of the value and type
    pub constant: for<'a> fn(Attribute<'a>, Type<'a>) -> BoxedOp<'a>,
    /// A float comparison of two operands of the type
    pub cmp: for<'a> fn(P, ValueId, ValueId, Fmf, Type<'a>) -> BoxedOp<'a>,
    /// A bitwise op of two `i1`s
    pub bit: for<'a> fn(BitOp, ValueId, ValueId, Type<'a>) -> BoxedOp<'a>,
    /// A select by an `i1` between two values of the type
    pub select: for<'a> fn(ValueId, ValueId, ValueId, Type<'a>) -> BoxedOp<'a>,
}

impl ComplexFlavor {
    pub const ARITH: ComplexFlavor = ComplexFlavor { float: arith_float, constant: arith_constant, cmp: arith_cmp, bit: arith_bit, select: arith_select };
}

fn arith_float<'a>(k: FloatOp, a: &[ValueId], fmf: Fmf, ty: Type<'a>) -> BoxedOp<'a> {
    use alloc::boxed::Box;
    use mlirformat::math;
    let f = Some(fmf.attr());
    match k {
        FloatOp::Add => Box::new(arith::AddF { lhs: a[0], rhs: a[1], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Sub => Box::new(arith::SubF { lhs: a[0], rhs: a[1], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Mul => Box::new(arith::MulF { lhs: a[0], rhs: a[1], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Div => Box::new(arith::DivF { lhs: a[0], rhs: a[1], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Neg => Box::new(arith::NegF { operand: a[0], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Maximum => Box::new(arith::MaximumF { lhs: a[0], rhs: a[1], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Minimum => Box::new(arith::MinimumF { lhs: a[0], rhs: a[1], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Pow => Box::new(math::PowFOp { lhs: a[0], rhs: a[1], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Fma => Box::new(math::FmaOp { a: a[0], b: a[1], c: a[2], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::CopySign => Box::new(math::CopySignOp { lhs: a[0], rhs: a[1], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Atan2 => Box::new(math::Atan2Op { lhs: a[0], rhs: a[1], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Abs => Box::new(math::AbsF { operand: a[0], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Cos => Box::new(math::CosOp { operand: a[0], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Sin => Box::new(math::SinOp { operand: a[0], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Exp => Box::new(math::ExpOp { operand: a[0], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Expm1 => Box::new(math::ExpM1Op { operand: a[0], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Log => Box::new(math::LogOp { operand: a[0], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Log1p => Box::new(math::Log1pOp { operand: a[0], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Sqrt => Box::new(math::SqrtOp { operand: a[0], fastmath: f, result: ty, ..Default::default() }),
        FloatOp::Rsqrt => Box::new(math::RsqrtOp { operand: a[0], fastmath: f, result: ty, ..Default::default() }),
    }
}

fn arith_constant<'a>(value: Attribute<'a>, ty: Type<'a>) -> BoxedOp<'a> {
    alloc::boxed::Box::new(arith::Constant { value, result: ty, ..Default::default() })
}

fn arith_cmp<'a>(p: P, a: ValueId, b: ValueId, fmf: Fmf, ty: Type<'a>) -> BoxedOp<'a> {
    alloc::boxed::Box::new(arith::CmpF { predicate: p, lhs: a, rhs: b, fastmath: Some(fmf.attr()), ty, result: Type::I1, ..Default::default() })
}

fn arith_bit<'a>(k: BitOp, a: ValueId, b: ValueId, ty: Type<'a>) -> BoxedOp<'a> {
    use alloc::boxed::Box;
    match k {
        BitOp::And => Box::new(arith::AndI { lhs: a, rhs: b, result: ty, ..Default::default() }),
        BitOp::Or => Box::new(arith::OrI { lhs: a, rhs: b, result: ty, ..Default::default() }),
        BitOp::Xor => Box::new(arith::XOrI { lhs: a, rhs: b, result: ty, ..Default::default() }),
    }
}

fn arith_select<'a>(c: ValueId, a: ValueId, b: ValueId, ty: Type<'a>) -> BoxedOp<'a> {
    alloc::boxed::Box::new(arith::Select { condition: c, true_value: a, false_value: b, condition_ty: Type::I1, result: ty, ..Default::default() })
}

pub struct Cx<'c, 'r, 'a, 'p> {
    cr: &'c mut ConversionRewriter<'r, 'a, 'p>,
    pub et: Type<'a>,
    ct: Type<'a>,
    pub flavor: ComplexFlavor,
}

impl<'a> Cx<'_, '_, 'a, '_> {
    pub fn new<'c, 'r, 'p>(cr: &'c mut ConversionRewriter<'r, 'a, 'p>, ct: Type<'a>) -> Cx<'c, 'r, 'a, 'p> {
        let et = match &ct {
            Type::Complex(e) => (**e).clone(),
            t => t.clone(),
        };
        Cx { cr, et, ct, flavor: ComplexFlavor::ARITH }
    }

    /// The single result of `op`, built here
    pub fn put(&mut self, op: BoxedOp<'a>) -> ValueId {
        let o = self.cr.rw.emit_box(op);
        self.cr.rw.body[o].results[0]
    }

    fn f(&mut self, k: FloatOp, ops: &[ValueId], fmf: Fmf) -> ValueId {
        let ty = self.et.clone();
        let op = (self.flavor.float)(k, ops, fmf, ty);
        self.put(op)
    }

    fn kind(&self) -> FloatKind {
        match self.et {
            Type::Float(k) => k,
            _ => FloatKind::F32,
        }
    }

    fn cst(&mut self, v: f64) -> ValueId {
        let k = self.kind();
        self.float(ApFloat::from_f64(k, v).expect("a float"))
    }

    fn float(&mut self, v: ApFloat) -> ValueId {
        let ty = self.et.clone();
        let attr: Attribute<'a> = Const::scalar(Scalar::Float(v), ty.clone()).into();
        let op = (self.flavor.constant)(attr, ty);
        self.put(op)
    }

    fn inf(&mut self, negative: bool) -> ValueId {
        self.cst(if negative { f64::NEG_INFINITY } else { f64::INFINITY })
    }

    fn nan(&mut self) -> ValueId {
        let k = self.kind();
        self.float(ApFloat::nan(k))
    }

    fn re(&mut self, c: ValueId) -> ValueId {
        let ty = self.et.clone();
        self.cr.emit(complex::ReOp { complex: c, ty: self.cr.ty(c), result: ty, ..Default::default() })
    }

    fn im(&mut self, c: ValueId) -> ValueId {
        let ty = self.et.clone();
        self.cr.emit(complex::ImOp { complex: c, ty: self.cr.ty(c), result: ty, ..Default::default() })
    }

    fn create(&mut self, re: ValueId, im: ValueId) -> ValueId {
        let ty = self.ct.clone();
        self.cr.emit(complex::CreateOp { real: re, imaginary: im, elem: self.cr.ty(re), complex: ty, ..Default::default() })
    }

    fn complex_mul(&mut self, a: ValueId, b: ValueId, fmf: Fmf) -> ValueId {
        let ty = self.ct.clone();
        self.cr.emit(complex::MulOp { lhs: a, rhs: b, fastmath: Some(fmf.attr()), result: ty, ..Default::default() })
    }

    fn complex_add(&mut self, a: ValueId, b: ValueId, fmf: Fmf) -> ValueId {
        let ty = self.ct.clone();
        self.cr.emit(complex::AddOp { lhs: a, rhs: b, fastmath: Some(fmf.attr()), result: ty, ..Default::default() })
    }

    fn complex_div(&mut self, a: ValueId, b: ValueId, fmf: Fmf) -> ValueId {
        let ty = self.ct.clone();
        self.cr.emit(complex::DivOp { lhs: a, rhs: b, fastmath: Some(fmf.attr()), result: ty, ..Default::default() })
    }

    fn complex_pow(&mut self, a: ValueId, b: ValueId, fmf: Fmf) -> ValueId {
        let ty = self.ct.clone();
        self.cr.emit(complex::PowOp { lhs: a, rhs: b, fastmath: Some(fmf.attr()), result: ty, ..Default::default() })
    }

    fn complex_sqrt(&mut self, a: ValueId, fmf: Fmf) -> ValueId {
        let ty = self.ct.clone();
        self.cr.emit(complex::SqrtOp { complex: a, fastmath: Some(fmf.attr()), ty, ..Default::default() })
    }

    fn complex_log(&mut self, a: ValueId, fmf: Fmf) -> ValueId {
        let ty = self.ct.clone();
        self.cr.emit(complex::LogOp { complex: a, fastmath: Some(fmf.attr()), ty, ..Default::default() })
    }

    fn cmp(&mut self, p: P, a: ValueId, b: ValueId, fmf: Fmf) -> ValueId {
        let ty = self.cr.ty(a);
        let op = (self.flavor.cmp)(p, a, b, fmf, ty);
        self.put(op)
    }

    fn and(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let ty = self.cr.ty(a);
        let op = (self.flavor.bit)(BitOp::And, a, b, ty);
        self.put(op)
    }

    fn or(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let ty = self.cr.ty(a);
        let op = (self.flavor.bit)(BitOp::Or, a, b, ty);
        self.put(op)
    }

    fn select(&mut self, c: ValueId, a: ValueId, b: ValueId) -> ValueId {
        let ty = self.cr.rw.body[a].ty.clone();
        let op = (self.flavor.select)(c, a, b, ty);
        self.put(op)
    }

    pub fn field(&mut self, v: ValueId, i: i64) -> ValueId {
        let ty = self.et.clone();
        self.cr.emit(llvm::ExtractValueOp { container: v, position: Attribute::DenseArray { ty: Type::int(64), values: alloc::vec![alloc::format!("{i}").into()].into() }, container_ty: self.cr.ty(v), res: ty, ..Default::default() })
    }

    pub fn pack(&mut self, st: Type<'a>, re: ValueId, im: ValueId) -> ValueId {
        let v = self.cr.emit(llvm::PoisonOp { res: st, ..Default::default() });
        self.insert(v, re, im)
    }

    pub fn insert(&mut self, mut v: ValueId, re: ValueId, im: ValueId) -> ValueId {
        let st = self.cr.rw.body[v].ty.clone();
        for (i, x) in [re, im].into_iter().enumerate() {
            let p = Attribute::DenseArray { ty: Type::int(64), values: alloc::vec![alloc::format!("{i}").into()].into() };
            v = self.cr.emit(llvm::InsertValueOp { container: v, value: x, position: p, value_ty: self.cr.ty(x), res: st.clone(), ..Default::default() });
        }
        v
    }

    pub fn add(&mut self, a: ValueId, b: ValueId, f: Fmf) -> ValueId {
        self.f(FloatOp::Add, &[a, b], f)
    }

    pub fn sub(&mut self, a: ValueId, b: ValueId, f: Fmf) -> ValueId {
        self.f(FloatOp::Sub, &[a, b], f)
    }

    pub fn mul(&mut self, a: ValueId, b: ValueId, f: Fmf) -> ValueId {
        self.f(FloatOp::Mul, &[a, b], f)
    }

    fn div(&mut self, a: ValueId, b: ValueId, f: Fmf) -> ValueId {
        self.f(FloatOp::Div, &[a, b], f)
    }

    fn m(&mut self, k: FloatOp, a: ValueId, f: Fmf) -> ValueId {
        self.f(k, &[a], f)
    }

    #[ops(self, fmf = f2)]
    fn abs(&mut self, real: ValueId, imag: ValueId, fmf: Fmf, fun: AbsFn) -> ValueId {
        let one = 1.0;
        let ar = self.m(FloatOp::Abs, real, fmf);
        let ai = self.m(FloatOp::Abs, imag, fmf);
        let mut max = self.f(FloatOp::Maximum, &[ar, ai], fmf);
        let mut min = self.f(FloatOp::Minimum, &[ar, ai], fmf);
        let f2 = fmf.without_nan_inf();
        let ratio = min / max;
        let mut sq1 = ratio * ratio + one;
        if fun == AbsFn::Rsqrt {
            sq1 = self.m(FloatOp::Rsqrt, sq1, f2);
            min = self.m(FloatOp::Rsqrt, min, f2);
            max = self.m(FloatOp::Rsqrt, max, f2);
        }
        let result = if fun == AbsFn::Sqrt {
            let quarter = 0.25;
            let s = self.m(FloatOp::Sqrt, max, f2);
            let p = self.f(FloatOp::Pow, &[sq1, quarter], f2);
            s * p
        } else {
            let s = self.m(FloatOp::Sqrt, sq1, f2);
            max * s
        };
        let nan = self.cmp(P::uno, result, result, f2);
        self.select(nan, min, result)
    }

    fn poly(&mut self, arg: ValueId, coeffs: &[f64], fmf: Fmf) -> ValueId {
        let mut p = self.cst(coeffs[0]);
        for c in &coeffs[1..] {
            let k = self.cst(*c);
            p = self.f(FloatOp::Fma, &[p, arg, k], fmf);
        }
        p
    }

    #[ops(self, fmf = f)]
    pub fn div_algebraic(&mut self, lr: ValueId, li: ValueId, rr: ValueId, ri: ValueId, f: Fmf) -> (ValueId, ValueId) {
        let norm = rr * rr + ri * ri;
        let rnum = lr * rr + li * ri;
        let inum = li * rr - lr * ri;
        (rnum / norm, inum / norm)
    }

    #[ops(self, fmf = f)]
    pub fn div_range_reduction(&mut self, lr: ValueId, li: ValueId, rr: ValueId, ri: ValueId, f: Fmf) -> (ValueId, ValueId) {
        let n = Fmf::NONE;
        let ratio1 = rr / ri;
        let denom1 = ri + ratio1 * rr;
        let r1 = (lr * ratio1 + li) / denom1;
        let i1 = (li * ratio1 - lr) / denom1;
        let ratio2 = ri / rr;
        let denom2 = rr + ratio2 * ri;
        let r2 = (lr + li * ratio2) / denom2;
        let i2 = (li - lr * ratio2) / denom2;
        let zero = 0.0;
        let rra = self.m(FloatOp::Abs, rr, f);
        let rrz = self.cmp(P::oeq, rra, zero, n);
        let ria = self.m(FloatOp::Abs, ri, f);
        let riz = self.cmp(P::oeq, ria, zero, n);
        let lrn = self.cmp(P::ord, lr, zero, n);
        let lin = self.cmp(P::ord, li, zero, n);
        let is_inf = (lrn | lin) & (rrz & riz);
        let inf = self.inf(false);
        let infs = self.f(FloatOp::CopySign, &[inf, rr], n);
        let infr = infs * lr;
        let infi = infs * li;
        let rrf = self.cmp(P::one, rra, inf, n);
        let rif = self.cmp(P::one, ria, inf, n);
        let rf = rrf & rif;
        let lra = self.m(FloatOp::Abs, lr, f);
        let lri = self.cmp(P::oeq, lra, inf, n);
        let lia = self.m(FloatOp::Abs, li, f);
        let lii = self.cmp(P::oeq, lia, inf, n);
        let inf_fin = (lri | lii) & rf;
        let one = 1.0;
        let s = self.select(lri, one, zero);
        let lris = self.f(FloatOp::CopySign, &[s, lr], n);
        let s = self.select(lii, one, zero);
        let liis = self.f(FloatOp::CopySign, &[s, li], n);
        let r3 = inf * (lris * rr + liis * ri);
        let a = lris * ri;
        let i3 = inf * (liis * rr - a);
        let lrf = self.cmp(P::one, lra, inf, n);
        let lif = self.cmp(P::one, lia, inf, n);
        let lf = lrf & lif;
        let rri = self.cmp(P::oeq, rra, inf, n);
        let rii = self.cmp(P::oeq, ria, inf, n);
        let fin_inf = lf & (rri | rii);
        let s = self.select(rri, one, zero);
        let rris = self.f(FloatOp::CopySign, &[s, rr], n);
        let s = self.select(rii, one, zero);
        let riis = self.f(FloatOp::CopySign, &[s, ri], n);
        let r4 = zero * (lr * rris + li * riis);
        let i4 = zero * (li * rris - lr * riis);
        let smaller = self.cmp(P::olt, rra, ria, n);
        let r5 = self.select(smaller, r1, r2);
        let i5 = self.select(smaller, i1, i2);
        let rs3 = self.select(fin_inf, r4, r5);
        let is3 = self.select(fin_inf, i4, i5);
        let rs2 = self.select(inf_fin, r3, rs3);
        let is2 = self.select(inf_fin, i3, is3);
        let rs1 = self.select(is_inf, infr, rs2);
        let is1 = self.select(is_inf, infi, is2);
        let rn = self.cmp(P::uno, r5, zero, n);
        let inn = self.cmp(P::uno, i5, zero, n);
        let both = rn & inn;
        (self.select(both, rs1, r5), self.select(both, is1, i5))
    }

    pub fn neg(&mut self, x: ValueId, f: Fmf) -> ValueId {
        self.f(FloatOp::Neg, &[x], f)
    }

    pub fn fma(&mut self, a: ValueId, b: ValueId, c: ValueId, f: Fmf) -> ValueId {
        self.f(FloatOp::Fma, &[a, b, c], f)
    }

    fn xor(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let ty = self.cr.ty(a);
        let op = (self.flavor.bit)(BitOp::Xor, a, b, ty);
        self.put(op)
    }

    #[ops(self, fmf = fmf)]
    fn trig(&mut self, x: ValueId, fmf: Fmf, cos_op: bool) -> ValueId {
        let (re, im) = (self.re(x), self.im(x));
        let half = 0.5;
        let e = self.m(FloatOp::Exp, im, fmf);
        let se = half * e;
        let re_e = half / e;
        let sin = self.m(FloatOp::Sin, re, fmf);
        let cos = self.m(FloatOp::Cos, re, fmf);
        let (r, i) = if cos_op {
            let r = (re_e + se) * cos;
            let i = (re_e - se) * sin;
            (r, i)
        } else {
            let r = (se + re_e) * sin;
            let i = (se - re_e) * cos;
            (r, i)
        };
        self.create(r, i)
    }

    #[ops(self, fmf = fmf)]
    fn tan_tanh(&mut self, x: ValueId, fmf: Fmf, tan: bool) -> ValueId {
        let (mut re, mut im) = (self.re(x), self.im(x));
        let neg_one = -1.0;
        if tan {
            core::mem::swap(&mut re, &mut im);
            re = re * neg_one;
        }
        let inf = self.inf(false);
        let four = 4.0;
        let two_re = re + re;
        let neg_two_re = neg_one * two_re;
        let e1 = self.m(FloatOp::Expm1, two_re, fmf);
        let e2 = self.m(FloatOp::Expm1, neg_two_re, fmf);
        let rnum = e1 - e2;
        let ci = self.m(FloatOp::Cos, im, fmf);
        let two_cos = ci * ci * four;
        let si = self.m(FloatOp::Sin, im, fmf);
        let inum = four * (ci * si);
        let esum = e1 + e2;
        let denom = esum + two_cos;
        let is_inf = self.cmp(P::oeq, esum, inf, fmf);
        let limit = self.f(FloatOp::CopySign, &[neg_one, re], fmf);
        let t = rnum / denom;
        let mut r = self.select(is_inf, limit, t);
        let mut i = inum / denom;
        if !fmf.finite() {
            let ar = self.m(FloatOp::Abs, re, fmf);
            let zero = 0.0;
            let nan = self.nan();
            let ari = self.cmp(P::oeq, ar, inf, fmf);
            let iz = self.cmp(P::oeq, im, zero, fmf);
            let t = self.cr.emit(arith::Constant { value: Attribute::Bool(true), result: Type::int(1), ..Default::default() });
            let arni = ari ^ t;
            let inn = self.cmp(P::uno, inum, inum, fmf);
            let rnan = inn & arni;
            let izero = iz | (ari & inn);
            r = self.select(rnan, nan, r);
            i = self.select(izero, zero, i);
        }
        if tan {
            core::mem::swap(&mut r, &mut i);
            i = i * neg_one;
        }
        self.create(r, i)
    }

    fn pow(&mut self, lhs: ValueId, c: ValueId, d: ValueId, fmf: Fmf) -> ValueId {
        let a = self.re(lhs);
        let b = self.im(lhs);
        let et = self.et.clone();
        let abs = self.cr.emit(complex::AbsOp { complex: lhs, fastmath: Some(fmf.attr()), ty: self.cr.ty(lhs), result: et, ..Default::default() });
        let abs_c = self.f(FloatOp::Pow, &[abs, c], fmf);
        let neg_d = self.f(FloatOp::Neg, &[d], fmf);
        let arg = self.f(FloatOp::Atan2, &[b, a], fmf);
        let t = self.mul(neg_d, arg, fmf);
        let e = self.m(FloatOp::Exp, t, fmf);
        let coeff = self.mul(abs_c, e, fmf);
        let ln = self.m(FloatOp::Log, abs, fmf);
        let carg = self.mul(c, arg, fmf);
        let dln = self.mul(d, ln, fmf);
        let q = self.add(carg, dln, fmf);
        let cq = self.m(FloatOp::Cos, q, fmf);
        let sq = self.m(FloatOp::Sin, q, fmf);
        let inf = self.inf(false);
        let zero = self.cst(0.0);
        let one = self.cst(1.0);
        let c_one = self.create(one, zero);
        let c_zero = self.create(zero, zero);
        let c_inf = self.create(inf, zero);
        let abs0 = self.cmp(P::oeq, abs, zero, fmf);
        let d0 = self.cmp(P::oeq, d, zero, fmf);
        let c0 = self.cmp(P::oeq, c, zero, fmf);
        let b0 = self.cmp(P::oeq, b, zero, fmf);
        let zle = self.cmp(P::ole, zero, c, fmf);
        let ccos = self.mul(coeff, cq, fmf);
        let csin = self.mul(coeff, sq, fmf);
        let one_or_zero = self.select(c0, c_one, c_zero);
        let cs = self.create(ccos, csin);
        let t = self.and(abs0, d0);
        let t = self.and(t, zle);
        let cut0 = self.select(t, one_or_zero, cs);
        let rhs0 = self.and(c0, d0);
        let cut1 = self.select(rhs0, c_one, cut0);
        let t = self.cmp(P::oeq, a, one, fmf);
        let lhs1 = self.and(t, b0);
        let cut2 = self.select(lhs1, c_one, cut1);
        let t = self.cmp(P::oeq, a, inf, fmf);
        let lhs_inf = self.and(t, b0);
        let t = self.cmp(P::ogt, c, zero, fmf);
        let gt0 = self.and(d0, t);
        let t = self.and(lhs_inf, gt0);
        let cut3 = self.select(t, c_inf, cut2);
        let t = self.cmp(P::olt, c, zero, fmf);
        let lt0 = self.and(d0, t);
        let t = self.and(lhs_inf, lt0);
        self.select(t, c_zero, cut3)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AbsFn {
    Abs,
    Sqrt,
    Rsqrt,
}

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct ComplexToStd;

#[patterns(improved: bool, builder = Self::cx)]
impl ComplexToStd {
    fn cx<'c, 'r, 'a, 'p>(cr: &'c mut Cr<'r, 'a, 'p>, op: OpId) -> Cx<'c, 'r, 'a, 'p> {
        let ty = cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone();
        Cx::new(cr, ty)
    }

    #[convert(complex::AbsOp)]
    fn abs(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, fmf: Fmf) -> ValueId {
        let (re, im) = (b.re(x), b.im(x));
        b.abs(re, im, fmf, AbsFn::Abs)
    }

    #[convert(complex::AngleOp)]
    fn angle(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, fmf: Fmf) -> ValueId {
        let (re, im) = (b.re(x), b.im(x));
        b.f(FloatOp::Atan2, &[im, re], fmf)
    }

    #[convert(complex::Atan2Op)]
    fn atan2(b: &mut Cx<'_, '_, '_, '_>, lhs: ValueId, rhs: ValueId, fmf: Fmf) -> ValueId {
        let r2 = b.complex_mul(rhs, rhs, fmf);
        let l2 = b.complex_mul(lhs, lhs, fmf);
        let s = b.complex_add(r2, l2, fmf);
        let sq = b.complex_sqrt(s, fmf);
        let zero = b.cst(0.0);
        let one = b.cst(1.0);
        let i = b.create(zero, one);
        let il = b.complex_mul(i, lhs, fmf);
        let ril = b.complex_add(rhs, il, fmf);
        let d = b.complex_div(ril, sq, fmf);
        let l = b.complex_log(d, fmf);
        let neg_one = b.cst(-1.0);
        let ni = b.create(zero, neg_one);
        b.complex_mul(ni, l, fmf)
    }

    #[convert(complex::AddOp)]
    #[ops(b, fmf = fmf)]
    fn add(b: &mut Cx<'_, '_, '_, '_>, l: ValueId, r: ValueId, fmf: Fmf) -> ValueId {
        let re = b.re(l) + b.re(r);
        let im = b.im(l) + b.im(r);
        b.create(re, im)
    }

    #[convert(complex::SubOp)]
    #[ops(b, fmf = fmf)]
    fn sub(b: &mut Cx<'_, '_, '_, '_>, l: ValueId, r: ValueId, fmf: Fmf) -> ValueId {
        let re = b.re(l) - b.re(r);
        let im = b.im(l) - b.im(r);
        b.create(re, im)
    }

    #[convert(complex::EqualOp)]
    #[ops(b)]
    fn eq(b: &mut Cx<'_, '_, '_, '_>, l: ValueId, r: ValueId) -> ValueId {
        let (lr, li, rr, ri) = (b.re(l), b.im(l), b.re(r), b.im(r));
        b.cmp(P::oeq, lr, rr, Fmf::NONE) & b.cmp(P::oeq, li, ri, Fmf::NONE)
    }

    #[convert(complex::NotEqualOp)]
    #[ops(b)]
    fn neq(b: &mut Cx<'_, '_, '_, '_>, l: ValueId, r: ValueId) -> ValueId {
        let (lr, li, rr, ri) = (b.re(l), b.im(l), b.re(r), b.im(r));
        b.cmp(P::une, lr, rr, Fmf::NONE) | b.cmp(P::une, li, ri, Fmf::NONE)
    }

    #[convert(complex::ConjOp)]
    #[ops(b, fmf = Fmf::NONE)]
    fn conj(b: &mut Cx<'_, '_, '_, '_>, x: ValueId) -> ValueId {
        let (re, im) = (b.re(x), b.im(x));
        let ni = -im;
        b.create(re, ni)
    }

    #[convert(complex::CosOp)]
    fn cos(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, fmf: Fmf) -> ValueId {
        b.trig(x, fmf, true)
    }

    #[convert(complex::SinOp)]
    fn sin(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, fmf: Fmf) -> ValueId {
        b.trig(x, fmf, false)
    }

    #[convert(complex::ExpOp)]
    #[ops(b, fmf = fmf)]
    fn exp(b: &mut Cx<'_, '_, '_, '_>, z: ValueId, fmf: Fmf) -> ValueId {
        let (x, y) = (b.re(z), b.im(z));
        let zero = 0.0;
        let half = 0.5;
        let inf = b.inf(false);
        let exp = b.m(FloatOp::Exp, x, fmf);
        let eh = b.m(FloatOp::Exp, x * half, fmf);
        let cos = b.m(FloatOp::Cos, y, fmf);
        let sin = b.m(FloatOp::Sin, y, fmf);
        let ei = b.cmp(P::oeq, exp, inf, fmf);
        let yz = b.cmp(P::oeq, y, zero, Fmf::NONE);
        let rn = exp * cos;
        let ro = eh * cos * eh;
        let r = b.select(ei, ro, rn);
        let in_ = exp * sin;
        let io = eh * sin * eh;
        let inz = b.select(ei, io, in_);
        let i = b.select(yz, zero, inz);
        b.create(r, i)
    }

    #[convert(complex::Expm1Op)]
    #[ops(b, fmf = fmf)]
    fn expm1(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, fmf: Fmf) -> ValueId {
        let (re, im) = (b.re(x), b.im(x));
        let zero = 0.0;
        let one = 1.0;
        let em1 = b.m(FloatOp::Expm1, re, fmf);
        let er = em1 + one;
        let si = b.m(FloatOp::Sin, im, fmf);
        let neg_half = -0.5;
        let neg_one = -1.0;
        const K: [f64; 7] = [4.7377507964246204691685E-14, -1.1470284843425359765671E-11, 2.0876754287081521758361E-9, -2.7557319214999787979814E-7, 2.4801587301570552304991E-5, -1.3888888888888872993737E-3, 4.1666666666666666609054E-2];
        let cos = b.m(FloatOp::Cos, im, fmf);
        let large = cos + neg_one;
        let p2 = im * im;
        let p4 = p2 * p2;
        let poly = b.poly(p2, &K, fmf);
        let a = p4 * poly;
        let c = neg_half * p2;
        let small = fm(Fmf::NONE, a + c);
        let pi4 = 0.61685;
        let cond = b.cmp(P::oge, p2, pi4, fmf);
        let cm1 = b.select(cond, large, small);
        let ci = cm1 + one;
        let r = em1 * ci + cm1;
        let iz = b.cmp(P::oeq, im, zero, fmf);
        let t = er * si;
        let i = b.select(iz, zero, t);
        b.create(r, i)
    }

    #[convert(complex::LogOp)]
    fn log(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, fmf: Fmf) -> ValueId {
        let et = b.et.clone();
        let abs = b.cr.emit(complex::AbsOp { complex: x, fastmath: Some(fmf.attr()), ty: b.cr.ty(x), result: et, ..Default::default() });
        let r = b.m(FloatOp::Log, abs, fmf);
        let (re, im) = (b.re(x), b.im(x));
        let i = b.f(FloatOp::Atan2, &[im, re], fmf);
        b.create(r, i)
    }

    #[convert(complex::Log1pOp)]
    #[ops(b, fmf = fmf)]
    fn log1p(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, fmf: Fmf) -> ValueId {
        let (re, im) = (b.re(x), b.im(x));
        let half = 0.5;
        let one = 1.0;
        let rp1 = re + one;
        let arp1 = b.m(FloatOp::Abs, rp1, fmf);
        let ai = b.m(FloatOp::Abs, im, fmf);
        let max = b.f(FloatOp::Maximum, &[arp1, ai], fmf);
        let min = b.f(FloatOp::Minimum, &[arp1, ai], fmf);
        let use_re = b.cmp(P::ogt, rp1, ai, fmf);
        let mm1 = max - one;
        let m = b.select(use_re, re, mm1);
        let f2 = fmf.without_nan_inf();
        let ratio = fm(f2, min / max);
        let lm = b.m(FloatOp::Log1p, m, fmf);
        let ls = b.m(FloatOp::Log1p, fm(f2, ratio * ratio), f2);
        let r = fm(f2, half * ls + lm);
        let nan = b.cmp(P::uno, r, r, f2);
        let rr = b.select(nan, min, r);
        let i = b.f(FloatOp::Atan2, &[im, rp1], fmf);
        b.create(rr, i)
    }

    #[convert(complex::MulOp)]
    #[ops(b, fmf = fmf)]
    fn mul(b: &mut Cx<'_, '_, '_, '_>, l: ValueId, r: ValueId, fmf: Fmf) -> ValueId {
        let (lr, li, rr, ri) = (b.re(l), b.im(l), b.re(r), b.im(r));
        if fmf.contract() {
            let ii = b.mul(li, ri, fmf);
            let neg = b.neg(ii, fmf);
            let re = b.fma(lr, rr, neg, fmf);
            let ir = b.mul(li, rr, fmf);
            let im = b.fma(lr, ri, ir, fmf);
            return b.create(re, im);
        }
        let (lr_rr, li_ri) = (b.mul(lr, rr, fmf), b.mul(li, ri, fmf));
        let (li_rr, lr_ri) = (b.mul(li, rr, fmf), b.mul(lr, ri, fmf));
        let re = b.sub(lr_rr, li_ri, fmf);
        let im = b.add(li_rr, lr_ri, fmf);
        b.create(re, im)
    }

    #[convert(complex::NegOp)]
    #[ops(b, fmf = Fmf::NONE)]
    fn neg(b: &mut Cx<'_, '_, '_, '_>, x: ValueId) -> ValueId {
        let (re, im) = (b.re(x), b.im(x));
        let (nr, ni) = (-re, -im);
        b.create(nr, ni)
    }

    #[convert(complex::SignOp)]
    #[ops(b, fmf = fmf)]
    fn sign(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, fmf: Fmf) -> ValueId {
        let (re, im) = (b.re(x), b.im(x));
        let zero = 0.0;
        let z = b.cmp(P::oeq, re, zero, Fmf::NONE) & b.cmp(P::oeq, im, zero, Fmf::NONE);
        let et = b.et.clone();
        let abs = b.cr.emit(complex::AbsOp { complex: x, fastmath: Some(fmf.attr()), ty: b.cr.ty(x), result: et, ..Default::default() });
        let (rs, is) = (re / abs, im / abs);
        let s = b.create(rs, is);
        b.select(z, x, s)
    }

    #[convert(complex::SqrtOp)]
    #[ops(b, fmf = fmf)]
    fn sqrt(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, fmf: Fmf) -> ValueId {
        let zero = 0.0;
        let half = 0.5;
        let (re, im) = (b.re(x), b.im(x));
        let abs = b.abs(re, im, fmf, AbsFn::Sqrt);
        let arg = b.f(FloatOp::Atan2, &[im, re], fmf);
        let sa = arg * half;
        let cos = b.m(FloatOp::Cos, sa, fmf);
        let sin = b.m(FloatOp::Sin, sa, fmf);
        let sz = b.cmp(P::oeq, sin, zero, fmf);
        let mut r = abs * cos;
        let t = abs * sin;
        let mut i = b.select(sz, zero, t);
        if !fmf.finite() {
            let inf = b.inf(false);
            let ninf = b.inf(true);
            let nan = b.nan();
            let ai = b.m(FloatOp::Abs, im, fmf);
            let aii = b.cmp(P::oeq, ai, inf, fmf);
            let ain = b.cmp(P::one, ai, inf, fmf);
            let ri = b.cmp(P::oeq, re, inf, fmf);
            let rni = b.cmp(P::oeq, re, ninf, fmf);
            r = b.select(rni & ain, zero, r);
            r = b.select(aii | ri, inf, r);
            let isi = b.f(FloatOp::CopySign, &[inf, im], fmf);
            let t = b.cmp(P::uno, abs, abs, Fmf::NONE);
            i = b.select(t, nan, i);
            i = b.select(aii | rni, isi, i);
        }
        let z = b.cmp(P::oeq, abs, zero, fmf);
        r = b.select(z, zero, r);
        i = b.select(z, zero, i);
        b.create(r, i)
    }

    #[convert(complex::TanOp)]
    fn tan(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, fmf: Fmf) -> ValueId {
        b.tan_tanh(x, fmf, true)
    }

    #[convert(complex::TanhOp)]
    fn tanh(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, fmf: Fmf) -> ValueId {
        b.tan_tanh(x, fmf, false)
    }

    #[convert(complex::PowiOp)]
    fn powi(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, e: ValueId, fmf: Fmf) -> ValueId {
        let et = b.et.clone();
        let fe = b.cr.emit(arith::SIToFP { input: e, in_ty: b.cr.ty(e), out: et, ..Default::default() });
        let zero = b.cst(0.0);
        let ce = b.create(fe, zero);
        b.complex_pow(x, ce, fmf)
    }

    #[convert(complex::PowOp)]
    fn pow(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, y: ValueId, fmf: Fmf) -> ValueId {
        let (c, d) = (b.re(y), b.im(y));
        b.pow(x, c, d, fmf)
    }

    #[convert(complex::RsqrtOp)]
    #[ops(b, fmf = fmf)]
    fn rsqrt(b: &mut Cx<'_, '_, '_, '_>, x: ValueId, fmf: Fmf) -> ValueId {
        let zero = 0.0;
        let inf = b.inf(false);
        let neg_half = -0.5;
        let nan = b.nan();
        let (re, im) = (b.re(x), b.im(x));
        let abs = b.abs(re, im, fmf, AbsFn::Rsqrt);
        let arg = b.f(FloatOp::Atan2, &[im, re], fmf);
        let ra = arg * neg_half;
        let cos = b.m(FloatOp::Cos, ra, fmf);
        let sin = b.m(FloatOp::Sin, ra, fmf);
        let mut r = abs * cos;
        let mut i = abs * sin;
        if !fmf.finite() {
            let neg_one = -1.0;
            let rsz = b.f(FloatOp::CopySign, &[zero, re], fmf);
            let isz = b.f(FloatOp::CopySign, &[zero, im], fmf);
            let nisz = neg_one * isz;
            let ar = b.m(FloatOp::Abs, re, fmf);
            let ai = b.m(FloatOp::Abs, im, fmf);
            let aii = b.cmp(P::oeq, ai, inf, fmf);
            let rn = b.cmp(P::uno, re, re, fmf);
            let ri = b.cmp(P::oeq, ar, inf, fmf);
            let z = aii & rn | ri;
            r = b.select(z, rsz, r);
            i = b.select(z, nisz, i);
        }
        let z = b.cmp(P::oeq, re, zero, fmf) & b.cmp(P::oeq, im, zero, fmf);
        r = b.select(z, inf, r);
        i = b.select(z, nan, i);
        b.create(r, i)
    }

    #[convert(complex::DivOp, when = improved)]
    fn div_improved(b: &mut Cx<'_, '_, '_, '_>, l: ValueId, r: ValueId, fmf: Fmf) -> ValueId {
        let (lr, li, rr, ri) = (b.re(l), b.im(l), b.re(r), b.im(r));
        let (re, im) = b.div_range_reduction(lr, li, rr, ri, fmf);
        b.create(re, im)
    }

    #[convert(complex::DivOp, when = !improved)]
    fn div_basic(b: &mut Cx<'_, '_, '_, '_>, l: ValueId, r: ValueId, fmf: Fmf) -> ValueId {
        let (lr, li, rr, ri) = (b.re(l), b.im(l), b.re(r), b.im(r));
        let (re, im) = b.div_algebraic(lr, li, rr, ri, fmf);
        b.create(re, im)
    }
}

impl FromOp for Fmf {
    fn from_op(cr: &ConversionRewriter<'_, '_, '_>, op: OpId) -> Self {
        Fmf::of(cr, op)
    }
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/complex/convert_complex_to_standard.rs, to port onto SSA<O> ----

use crate::{ComplexToStd};
use mlirformat::Error;
use crate::pass;
use crate::{Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId, Run};

#[pass("convert-complex-to-standard")]
pub struct ConvertComplexToStandard {
    #[opt("complex-range", default = ComplexRange::Improved, from_str)]
    range: ComplexRange,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ComplexRange {
    Improved,
    Basic,
    None,
}

impl core::str::FromStr for ComplexRange {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        match s {
            "improved" => Ok(Self::Improved),
            "basic" => Ok(Self::Basic),
            "none" => Ok(Self::None),
            _ => Err(()),
        }
    }
}

impl Run for ConvertComplexToStandard {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let mut patterns = ConversionPatterns::default();
        ComplexToStd::populate(&mut patterns, self.range == ComplexRange::Improved);
        let mut target = ConversionTarget::default();
        target.legal_dialect("arith").legal_dialect("math").legal_op(crate::op_key!(mlirformat::complex::CreateOp)).legal_op(crate::op_key!(mlirformat::complex::ImOp)).legal_op(crate::op_key!(mlirformat::complex::ReOp));
        Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
    }
}
