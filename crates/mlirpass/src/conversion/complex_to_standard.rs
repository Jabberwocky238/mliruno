//! `convert-complex-to-standard` (upstream `ComplexToStandard.cpp`): complex ops as arith / math
//! on their real and imaginary parts (`complex.re`, `complex.im`, `complex.create` stay)
//!
//! The scalar ops are built through a [`Flavor`] (arith and math here; complex-to-llvm builds
//! llvm's in mlirllvm), a trait of associated functions: no function pointer.

use core::marker::PhantomData;

use alloc::vec::Vec;
use mlircontext::{ApFloat, Attribute, Const, Contains, FloatKind, OpId, Scalar, Type, ValueId, SSA};
use mlirformat::{arith, complex, math};
use moremath::Executor;

use crate::dialects::Fmf;
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

/// The float arithmetic a [`Flavor`] builds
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

/// The bitwise ops a [`Flavor`] builds on `i1`s
#[derive(Clone, Copy)]
pub enum BitOp {
    And,
    Or,
    Xor,
}

/// `arith.cmpf`'s predicates, by their numbers
#[derive(Clone, Copy)]
#[allow(non_camel_case_types)]
pub enum P {
    oeq = 1,
    ogt = 2,
    oge = 3,
    olt = 4,
    ole = 5,
    one = 6,
    ord = 7,
    une = 13,
    uno = 14,
}

/// How the lowering builds its scalar ops, at the rewriter's insertion point
pub trait Flavor<'a, O> {
    fn float(rw: &mut Rewriter<'_, 'a, O>, k: FloatOp, ops: &[ValueId], fmf: Fmf, ty: Type<'a>) -> ValueId;
    fn constant(rw: &mut Rewriter<'_, 'a, O>, value: Attribute<'a>, ty: Type<'a>) -> ValueId;
    fn cmp(rw: &mut Rewriter<'_, 'a, O>, p: P, a: ValueId, b: ValueId, fmf: Fmf, ty: Type<'a>) -> ValueId;
    fn bit(rw: &mut Rewriter<'_, 'a, O>, k: BitOp, a: ValueId, b: ValueId, ty: Type<'a>) -> ValueId;
    fn select(rw: &mut Rewriter<'_, 'a, O>, c: ValueId, a: ValueId, b: ValueId, ty: Type<'a>) -> ValueId;
}

/// The ops the arith / math flavor and the patterns make
pub trait ComplexStdRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<complex::ReOp<'a>> + Contains<complex::ImOp<'a>> + Contains<complex::CreateOp<'a>> + Contains<complex::MulOp<'a>> + Contains<complex::AddOp<'a>> + Contains<complex::DivOp<'a>> + Contains<complex::PowOp<'a>> + Contains<complex::SqrtOp<'a>> + Contains<complex::LogOp<'a>> + Contains<complex::AbsOp<'a>>
    + Contains<arith::AddF<'a>> + Contains<arith::SubF<'a>> + Contains<arith::MulF<'a>> + Contains<arith::DivF<'a>> + Contains<arith::NegF<'a>> + Contains<arith::MaximumF<'a>> + Contains<arith::MinimumF<'a>> + Contains<arith::Constant<'a>> + Contains<arith::CmpF<'a>> + Contains<arith::AndI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::XOrI<'a>> + Contains<arith::Select<'a>> + Contains<arith::SIToFP<'a>>
    + Contains<math::PowFOp<'a>> + Contains<math::FmaOp<'a>> + Contains<math::CopySignOp<'a>> + Contains<math::Atan2Op<'a>> + Contains<math::AbsF<'a>> + Contains<math::CosOp<'a>> + Contains<math::SinOp<'a>> + Contains<math::ExpOp<'a>> + Contains<math::ExpM1Op<'a>> + Contains<math::LogOp<'a>> + Contains<math::Log1pOp<'a>> + Contains<math::SqrtOp<'a>> + Contains<math::RsqrtOp<'a>>
{
}

impl<'a, O> ComplexStdRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<complex::ReOp<'a>> + Contains<complex::ImOp<'a>> + Contains<complex::CreateOp<'a>> + Contains<complex::MulOp<'a>> + Contains<complex::AddOp<'a>> + Contains<complex::DivOp<'a>> + Contains<complex::PowOp<'a>> + Contains<complex::SqrtOp<'a>> + Contains<complex::LogOp<'a>> + Contains<complex::AbsOp<'a>>
        + Contains<arith::AddF<'a>> + Contains<arith::SubF<'a>> + Contains<arith::MulF<'a>> + Contains<arith::DivF<'a>> + Contains<arith::NegF<'a>> + Contains<arith::MaximumF<'a>> + Contains<arith::MinimumF<'a>> + Contains<arith::Constant<'a>> + Contains<arith::CmpF<'a>> + Contains<arith::AndI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::XOrI<'a>> + Contains<arith::Select<'a>> + Contains<arith::SIToFP<'a>>
        + Contains<math::PowFOp<'a>> + Contains<math::FmaOp<'a>> + Contains<math::CopySignOp<'a>> + Contains<math::Atan2Op<'a>> + Contains<math::AbsF<'a>> + Contains<math::CosOp<'a>> + Contains<math::SinOp<'a>> + Contains<math::ExpOp<'a>> + Contains<math::ExpM1Op<'a>> + Contains<math::LogOp<'a>> + Contains<math::Log1pOp<'a>> + Contains<math::SqrtOp<'a>> + Contains<math::RsqrtOp<'a>>
{
}

/// The scalar ops as arith and math ops
pub struct Arith;

impl<'a, O: ComplexStdRegistry<'a>> Flavor<'a, O> for Arith {
    fn float(rw: &mut Rewriter<'_, 'a, O>, k: FloatOp, a: &[ValueId], fmf: Fmf, ty: Type<'a>) -> ValueId {
        let f = Some(fmf.attr());
        match k {
            FloatOp::Add => rw.put(arith::AddF { fastmath: f, ..Default::default() }, arith::AddF::state(arith::AddFParts { lhs: a[0], rhs: a[1], result: ty }, Vec::new(), None)),
            FloatOp::Sub => rw.put(arith::SubF { fastmath: f, ..Default::default() }, arith::SubF::state(arith::SubFParts { lhs: a[0], rhs: a[1], result: ty }, Vec::new(), None)),
            FloatOp::Mul => rw.put(arith::MulF { fastmath: f, ..Default::default() }, arith::MulF::state(arith::MulFParts { lhs: a[0], rhs: a[1], result: ty }, Vec::new(), None)),
            FloatOp::Div => rw.put(arith::DivF { fastmath: f, ..Default::default() }, arith::DivF::state(arith::DivFParts { lhs: a[0], rhs: a[1], result: ty }, Vec::new(), None)),
            FloatOp::Neg => rw.put(arith::NegF { fastmath: f }, arith::NegF::state(arith::NegFParts { operand: a[0], result: ty }, Vec::new(), None)),
            FloatOp::Maximum => rw.put(arith::MaximumF { fastmath: f }, arith::MaximumF::state(arith::MaximumFParts { lhs: a[0], rhs: a[1], result: ty }, Vec::new(), None)),
            FloatOp::Minimum => rw.put(arith::MinimumF { fastmath: f }, arith::MinimumF::state(arith::MinimumFParts { lhs: a[0], rhs: a[1], result: ty }, Vec::new(), None)),
            FloatOp::Pow => rw.put(math::PowFOp { fastmath: f }, math::PowFOp::state(math::PowFOpParts { lhs: a[0], rhs: a[1], result: ty }, Vec::new(), None)),
            FloatOp::Fma => rw.put(math::FmaOp { fastmath: f, ..Default::default() }, math::FmaOp::state(math::FmaOpParts { a: a[0], b: a[1], c: a[2], result: ty }, Vec::new(), None)),
            FloatOp::CopySign => rw.put(math::CopySignOp { fastmath: f }, math::CopySignOp::state(math::CopySignOpParts { lhs: a[0], rhs: a[1], result: ty }, Vec::new(), None)),
            FloatOp::Atan2 => rw.put(math::Atan2Op { fastmath: f }, math::Atan2Op::state(math::Atan2OpParts { lhs: a[0], rhs: a[1], result: ty }, Vec::new(), None)),
            FloatOp::Abs => rw.put(math::AbsF { fastmath: f }, math::AbsF::state(math::AbsFParts { operand: a[0], result: ty }, Vec::new(), None)),
            FloatOp::Cos => rw.put(math::CosOp { fastmath: f }, math::CosOp::state(math::CosOpParts { operand: a[0], result: ty }, Vec::new(), None)),
            FloatOp::Sin => rw.put(math::SinOp { fastmath: f }, math::SinOp::state(math::SinOpParts { operand: a[0], result: ty }, Vec::new(), None)),
            FloatOp::Exp => rw.put(math::ExpOp { fastmath: f }, math::ExpOp::state(math::ExpOpParts { operand: a[0], result: ty }, Vec::new(), None)),
            FloatOp::Expm1 => rw.put(math::ExpM1Op { fastmath: f }, math::ExpM1Op::state(math::ExpM1OpParts { operand: a[0], result: ty }, Vec::new(), None)),
            FloatOp::Log => rw.put(math::LogOp { fastmath: f }, math::LogOp::state(math::LogOpParts { operand: a[0], result: ty }, Vec::new(), None)),
            FloatOp::Log1p => rw.put(math::Log1pOp { fastmath: f }, math::Log1pOp::state(math::Log1pOpParts { operand: a[0], result: ty }, Vec::new(), None)),
            FloatOp::Sqrt => rw.put(math::SqrtOp { fastmath: f }, math::SqrtOp::state(math::SqrtOpParts { operand: a[0], result: ty }, Vec::new(), None)),
            FloatOp::Rsqrt => rw.put(math::RsqrtOp { fastmath: f }, math::RsqrtOp::state(math::RsqrtOpParts { operand: a[0], result: ty }, Vec::new(), None)),
        }
    }

    fn constant(rw: &mut Rewriter<'_, 'a, O>, value: Attribute<'a>, ty: Type<'a>) -> ValueId {
        rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result: ty }, Vec::new(), None))
    }

    fn cmp(rw: &mut Rewriter<'_, 'a, O>, p: P, a: ValueId, b: ValueId, fmf: Fmf, ty: Type<'a>) -> ValueId {
        let mut c = arith::CmpF { fastmath: Some(fmf.attr()), ..Default::default() };
        // mlirformat does not export the predicate's enum: it is set as the property it reads from
        let _ = mlirformat::Op::set_prop(&mut c, "predicate", Some(Attribute::i64(p as i64)));
        rw.put(c, arith::CmpF::state(arith::CmpFParts { lhs: a, rhs: b, ty, result: Type::I1 }, Vec::new(), None))
    }

    fn bit(rw: &mut Rewriter<'_, 'a, O>, k: BitOp, a: ValueId, b: ValueId, ty: Type<'a>) -> ValueId {
        match k {
            BitOp::And => rw.put(arith::AndI::default(), arith::AndI::state(arith::AndIParts { lhs: a, rhs: b, result: ty }, Vec::new(), None)),
            BitOp::Or => rw.put(arith::OrI::default(), arith::OrI::state(arith::OrIParts { lhs: a, rhs: b, result: ty }, Vec::new(), None)),
            BitOp::Xor => rw.put(arith::XOrI::default(), arith::XOrI::state(arith::XOrIParts { lhs: a, rhs: b, result: ty }, Vec::new(), None)),
        }
    }

    fn select(rw: &mut Rewriter<'_, 'a, O>, c: ValueId, a: ValueId, b: ValueId, ty: Type<'a>) -> ValueId {
        rw.put(arith::Select::default(), arith::Select::state(arith::SelectParts { condition: c, true_value: a, false_value: b, condition_ty: Type::I1, result: ty }, Vec::new(), None))
    }
}

/// What a lowering builds with: the rewriter, the element type `et` of the complex type `ct`
pub struct Cx<'c, 'r, 'a, O, F> {
    rw: &'c mut Rewriter<'r, 'a, O>,
    pub et: Type<'a>,
    ct: Type<'a>,
    flavor: PhantomData<F>,
}

impl<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>> Cx<'c, 'r, 'a, O, F> {
    pub fn new(rw: &'c mut Rewriter<'r, 'a, O>, ct: Type<'a>) -> Self {
        let et = match &ct {
            Type::Complex(e) => (**e).clone(),
            t => t.clone(),
        };
        Cx { rw, et, ct, flavor: PhantomData }
    }

    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn f(&mut self, k: FloatOp, ops: &[ValueId], fmf: Fmf) -> ValueId {
        let ty = self.et.clone();
        F::float(self.rw, k, ops, fmf, ty)
    }

    fn kind(&self) -> FloatKind {
        match self.et {
            Type::Float(k) => k,
            _ => FloatKind::F32,
        }
    }

    /// The constant `v` of the element type
    fn c(&mut self, v: f64) -> ValueId {
        let k = self.kind();
        self.float(ApFloat::from_f64(k, v).expect("a float"))
    }

    fn float(&mut self, v: ApFloat) -> ValueId {
        let ty = self.et.clone();
        let attr: Attribute<'a> = Const::scalar(Scalar::Float(v), ty.clone()).into();
        F::constant(self.rw, attr, ty)
    }

    fn inf(&mut self, negative: bool) -> ValueId {
        self.c(if negative { f64::NEG_INFINITY } else { f64::INFINITY })
    }

    fn nan(&mut self) -> ValueId {
        let k = self.kind();
        self.float(ApFloat::nan(k))
    }

    fn re(&mut self, c: ValueId) -> ValueId {
        let (ty, result) = (self.ty(c), self.et.clone());
        self.rw.put(complex::ReOp::default(), complex::ReOp::state(complex::ReOpParts { complex: c, ty, result }, Vec::new(), None))
    }

    fn im(&mut self, c: ValueId) -> ValueId {
        let (ty, result) = (self.ty(c), self.et.clone());
        self.rw.put(complex::ImOp::default(), complex::ImOp::state(complex::ImOpParts { complex: c, ty, result }, Vec::new(), None))
    }

    fn create(&mut self, re: ValueId, im: ValueId) -> ValueId {
        let (elem, complex) = (self.ty(re), self.ct.clone());
        self.rw.put(complex::CreateOp::default(), complex::CreateOp::state(complex::CreateOpParts { real: re, imaginary: im, elem, complex }, Vec::new(), None))
    }

    fn complex_mul(&mut self, a: ValueId, b: ValueId, fmf: Fmf) -> ValueId {
        let result = self.ct.clone();
        self.rw.put(complex::MulOp { fastmath: Some(fmf.attr()) }, complex::MulOp::state(complex::MulOpParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn complex_add(&mut self, a: ValueId, b: ValueId, fmf: Fmf) -> ValueId {
        let result = self.ct.clone();
        self.rw.put(complex::AddOp { fastmath: Some(fmf.attr()) }, complex::AddOp::state(complex::AddOpParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn complex_div(&mut self, a: ValueId, b: ValueId, fmf: Fmf) -> ValueId {
        let result = self.ct.clone();
        self.rw.put(complex::DivOp { fastmath: Some(fmf.attr()) }, complex::DivOp::state(complex::DivOpParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn complex_pow(&mut self, a: ValueId, b: ValueId, fmf: Fmf) -> ValueId {
        let result = self.ct.clone();
        self.rw.put(complex::PowOp { fastmath: Some(fmf.attr()) }, complex::PowOp::state(complex::PowOpParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn complex_sqrt(&mut self, a: ValueId, fmf: Fmf) -> ValueId {
        let ty = self.ct.clone();
        self.rw.put(complex::SqrtOp { fastmath: Some(fmf.attr()) }, complex::SqrtOp::state(complex::SqrtOpParts { complex: a, ty }, Vec::new(), None))
    }

    fn complex_log(&mut self, a: ValueId, fmf: Fmf) -> ValueId {
        let ty = self.ct.clone();
        self.rw.put(complex::LogOp { fastmath: Some(fmf.attr()) }, complex::LogOp::state(complex::LogOpParts { complex: a, ty }, Vec::new(), None))
    }

    fn complex_abs(&mut self, a: ValueId, fmf: Fmf) -> ValueId {
        let (ty, result) = (self.ty(a), self.et.clone());
        self.rw.put(complex::AbsOp { fastmath: Some(fmf.attr()) }, complex::AbsOp::state(complex::AbsOpParts { complex: a, ty, result }, Vec::new(), None))
    }

    fn sitofp(&mut self, e: ValueId) -> ValueId {
        let (in_ty, out) = (self.ty(e), self.et.clone());
        self.rw.put(arith::SIToFP::default(), arith::SIToFP::state(arith::SIToFPParts { input: e, in_ty, out }, Vec::new(), None))
    }

    fn cmp(&mut self, p: P, a: ValueId, b: ValueId, fmf: Fmf) -> ValueId {
        let ty = self.ty(a);
        F::cmp(self.rw, p, a, b, fmf, ty)
    }

    fn and(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let ty = self.ty(a);
        F::bit(self.rw, BitOp::And, a, b, ty)
    }

    fn or(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let ty = self.ty(a);
        F::bit(self.rw, BitOp::Or, a, b, ty)
    }

    fn xor(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let ty = self.ty(a);
        F::bit(self.rw, BitOp::Xor, a, b, ty)
    }

    fn select(&mut self, c: ValueId, a: ValueId, b: ValueId) -> ValueId {
        let ty = self.ty(a);
        F::select(self.rw, c, a, b, ty)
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

    pub fn neg(&mut self, x: ValueId, f: Fmf) -> ValueId {
        self.f(FloatOp::Neg, &[x], f)
    }

    pub fn fma(&mut self, a: ValueId, b: ValueId, c: ValueId, f: Fmf) -> ValueId {
        self.f(FloatOp::Fma, &[a, b, c], f)
    }

    fn m(&mut self, k: FloatOp, a: ValueId, f: Fmf) -> ValueId {
        self.f(k, &[a], f)
    }

    fn abs(&mut self, real: ValueId, imag: ValueId, fmf: Fmf, fun: AbsFn) -> ValueId {
        let one = self.c(1.0);
        let ar = self.m(FloatOp::Abs, real, fmf);
        let ai = self.m(FloatOp::Abs, imag, fmf);
        let mut max = self.f(FloatOp::Maximum, &[ar, ai], fmf);
        let mut min = self.f(FloatOp::Minimum, &[ar, ai], fmf);
        let f2 = fmf.without_nan_inf();
        // ratio = min / max; sq1 = ratio * ratio + 1, of the flags `f2`
        let ratio = self.div(min, max, f2);
        let rr = self.mul(ratio, ratio, f2);
        let mut sq1 = self.add(rr, one, f2);
        if fun == AbsFn::Rsqrt {
            sq1 = self.m(FloatOp::Rsqrt, sq1, f2);
            min = self.m(FloatOp::Rsqrt, min, f2);
            max = self.m(FloatOp::Rsqrt, max, f2);
        }
        let result = if fun == AbsFn::Sqrt {
            let quarter = self.c(0.25);
            let s = self.m(FloatOp::Sqrt, max, f2);
            let p = self.f(FloatOp::Pow, &[sq1, quarter], f2);
            self.mul(s, p, f2)
        } else {
            let s = self.m(FloatOp::Sqrt, sq1, f2);
            self.mul(max, s, f2)
        };
        let nan = self.cmp(P::uno, result, result, f2);
        self.select(nan, min, result)
    }

    fn poly(&mut self, arg: ValueId, coeffs: &[f64], fmf: Fmf) -> ValueId {
        let mut p = self.c(coeffs[0]);
        for c in &coeffs[1..] {
            let k = self.c(*c);
            p = self.f(FloatOp::Fma, &[p, arg, k], fmf);
        }
        p
    }

    pub fn div_algebraic(&mut self, lr: ValueId, li: ValueId, rr: ValueId, ri: ValueId, f: Fmf) -> (ValueId, ValueId) {
        // norm = rr * rr + ri * ri
        let a = self.mul(rr, rr, f);
        let b = self.mul(ri, ri, f);
        let norm = self.add(a, b, f);
        // rnum = lr * rr + li * ri
        let a = self.mul(lr, rr, f);
        let b = self.mul(li, ri, f);
        let rnum = self.add(a, b, f);
        // inum = li * rr - lr * ri
        let a = self.mul(li, rr, f);
        let b = self.mul(lr, ri, f);
        let inum = self.sub(a, b, f);
        (self.div(rnum, norm, f), self.div(inum, norm, f))
    }

    pub fn div_range_reduction(&mut self, lr: ValueId, li: ValueId, rr: ValueId, ri: ValueId, f: Fmf) -> (ValueId, ValueId) {
        let n = Fmf::NONE;
        let ratio1 = self.div(rr, ri, f);
        let t = self.mul(ratio1, rr, f);
        let denom1 = self.add(ri, t, f);
        let t = self.mul(lr, ratio1, f);
        let t = self.add(t, li, f);
        let r1 = self.div(t, denom1, f);
        let t = self.mul(li, ratio1, f);
        let t = self.sub(t, lr, f);
        let i1 = self.div(t, denom1, f);
        let ratio2 = self.div(ri, rr, f);
        let t = self.mul(ratio2, ri, f);
        let denom2 = self.add(rr, t, f);
        let t = self.mul(li, ratio2, f);
        let t = self.add(lr, t, f);
        let r2 = self.div(t, denom2, f);
        let t = self.mul(lr, ratio2, f);
        let t = self.sub(li, t, f);
        let i2 = self.div(t, denom2, f);
        let zero = self.c(0.0);
        let rra = self.m(FloatOp::Abs, rr, f);
        let rrz = self.cmp(P::oeq, rra, zero, n);
        let ria = self.m(FloatOp::Abs, ri, f);
        let riz = self.cmp(P::oeq, ria, zero, n);
        let lrn = self.cmp(P::ord, lr, zero, n);
        let lin = self.cmp(P::ord, li, zero, n);
        // is_inf = (lrn | lin) & (rrz & riz)
        let a = self.or(lrn, lin);
        let b = self.and(rrz, riz);
        let is_inf = self.and(a, b);
        let inf = self.inf(false);
        let infs = self.f(FloatOp::CopySign, &[inf, rr], n);
        let infr = self.mul(infs, lr, f);
        let infi = self.mul(infs, li, f);
        let rrf = self.cmp(P::one, rra, inf, n);
        let rif = self.cmp(P::one, ria, inf, n);
        let rf = self.and(rrf, rif);
        let lra = self.m(FloatOp::Abs, lr, f);
        let lri = self.cmp(P::oeq, lra, inf, n);
        let lia = self.m(FloatOp::Abs, li, f);
        let lii = self.cmp(P::oeq, lia, inf, n);
        let t = self.or(lri, lii);
        let inf_fin = self.and(t, rf);
        let one = self.c(1.0);
        let s = self.select(lri, one, zero);
        let lris = self.f(FloatOp::CopySign, &[s, lr], n);
        let s = self.select(lii, one, zero);
        let liis = self.f(FloatOp::CopySign, &[s, li], n);
        // r3 = inf * (lris * rr + liis * ri)
        let a = self.mul(lris, rr, f);
        let b = self.mul(liis, ri, f);
        let t = self.add(a, b, f);
        let r3 = self.mul(inf, t, f);
        let a = self.mul(lris, ri, f);
        // i3 = inf * (liis * rr - a)
        let b = self.mul(liis, rr, f);
        let t = self.sub(b, a, f);
        let i3 = self.mul(inf, t, f);
        let lrf = self.cmp(P::one, lra, inf, n);
        let lif = self.cmp(P::one, lia, inf, n);
        let lf = self.and(lrf, lif);
        let rri = self.cmp(P::oeq, rra, inf, n);
        let rii = self.cmp(P::oeq, ria, inf, n);
        let t = self.or(rri, rii);
        let fin_inf = self.and(lf, t);
        let s = self.select(rri, one, zero);
        let rris = self.f(FloatOp::CopySign, &[s, rr], n);
        let s = self.select(rii, one, zero);
        let riis = self.f(FloatOp::CopySign, &[s, ri], n);
        // r4 = zero * (lr * rris + li * riis)
        let a = self.mul(lr, rris, f);
        let b = self.mul(li, riis, f);
        let t = self.add(a, b, f);
        let r4 = self.mul(zero, t, f);
        // i4 = zero * (li * rris - lr * riis)
        let a = self.mul(li, rris, f);
        let b = self.mul(lr, riis, f);
        let t = self.sub(a, b, f);
        let i4 = self.mul(zero, t, f);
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
        let both = self.and(rn, inn);
        (self.select(both, rs1, r5), self.select(both, is1, i5))
    }

    fn trig(&mut self, x: ValueId, fmf: Fmf, cos_op: bool) -> ValueId {
        let (re, im) = (self.re(x), self.im(x));
        let half = self.c(0.5);
        let e = self.m(FloatOp::Exp, im, fmf);
        let se = self.mul(half, e, fmf);
        let re_e = self.div(half, e, fmf);
        let sin = self.m(FloatOp::Sin, re, fmf);
        let cos = self.m(FloatOp::Cos, re, fmf);
        let (r, i) = if cos_op {
            let t = self.add(re_e, se, fmf);
            let r = self.mul(t, cos, fmf);
            let t = self.sub(re_e, se, fmf);
            let i = self.mul(t, sin, fmf);
            (r, i)
        } else {
            let t = self.add(se, re_e, fmf);
            let r = self.mul(t, sin, fmf);
            let t = self.sub(se, re_e, fmf);
            let i = self.mul(t, cos, fmf);
            (r, i)
        };
        self.create(r, i)
    }

    fn tan_tanh(&mut self, x: ValueId, fmf: Fmf, tan: bool) -> ValueId {
        let (mut re, mut im) = (self.re(x), self.im(x));
        let neg_one = self.c(-1.0);
        if tan {
            core::mem::swap(&mut re, &mut im);
            re = self.mul(re, neg_one, fmf);
        }
        let inf = self.inf(false);
        let four = self.c(4.0);
        let two_re = self.add(re, re, fmf);
        let neg_two_re = self.mul(neg_one, two_re, fmf);
        let e1 = self.m(FloatOp::Expm1, two_re, fmf);
        let e2 = self.m(FloatOp::Expm1, neg_two_re, fmf);
        let rnum = self.sub(e1, e2, fmf);
        let ci = self.m(FloatOp::Cos, im, fmf);
        // two_cos = ci * ci * four
        let t = self.mul(ci, ci, fmf);
        let two_cos = self.mul(t, four, fmf);
        let si = self.m(FloatOp::Sin, im, fmf);
        // inum = four * (ci * si)
        let t = self.mul(ci, si, fmf);
        let inum = self.mul(four, t, fmf);
        let esum = self.add(e1, e2, fmf);
        let denom = self.add(esum, two_cos, fmf);
        let is_inf = self.cmp(P::oeq, esum, inf, fmf);
        let limit = self.f(FloatOp::CopySign, &[neg_one, re], fmf);
        let t = self.div(rnum, denom, fmf);
        let mut r = self.select(is_inf, limit, t);
        let mut i = self.div(inum, denom, fmf);
        if !fmf.finite() {
            let ar = self.m(FloatOp::Abs, re, fmf);
            let zero = self.c(0.0);
            let nan = self.nan();
            let ari = self.cmp(P::oeq, ar, inf, fmf);
            let iz = self.cmp(P::oeq, im, zero, fmf);
            let t = F::constant(self.rw, Attribute::Bool(true), Type::int(1));
            let arni = self.xor(ari, t);
            let inn = self.cmp(P::uno, inum, inum, fmf);
            let rnan = self.and(inn, arni);
            // izero = iz | (ari & inn)
            let t = self.and(ari, inn);
            let izero = self.or(iz, t);
            r = self.select(rnan, nan, r);
            i = self.select(izero, zero, i);
        }
        if tan {
            core::mem::swap(&mut r, &mut i);
            i = self.mul(i, neg_one, fmf);
        }
        self.create(r, i)
    }

    fn pow(&mut self, lhs: ValueId, c: ValueId, d: ValueId, fmf: Fmf) -> ValueId {
        let a = self.re(lhs);
        let b = self.im(lhs);
        let abs = self.complex_abs(lhs, fmf);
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
        let zero = self.c(0.0);
        let one = self.c(1.0);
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

/// A complex op's lowering onto its parts (`x` its operands, `fmf` its fast-math flags)
pub trait Lowering {
    const NAME: &'static str;
    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId;
}

impl Lowering for complex::AbsOp<'_> {
    const NAME: &'static str = "complex.abs";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (re, im) = (b.re(x[0]), b.im(x[0]));
        b.abs(re, im, fmf, AbsFn::Abs)
    }
}

impl Lowering for complex::AngleOp<'_> {
    const NAME: &'static str = "complex.angle";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (re, im) = (b.re(x[0]), b.im(x[0]));
        b.f(FloatOp::Atan2, &[im, re], fmf)
    }
}

impl Lowering for complex::Atan2Op<'_> {
    const NAME: &'static str = "complex.atan2";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (lhs, rhs) = (x[0], x[1]);
        let r2 = b.complex_mul(rhs, rhs, fmf);
        let l2 = b.complex_mul(lhs, lhs, fmf);
        let s = b.complex_add(r2, l2, fmf);
        let sq = b.complex_sqrt(s, fmf);
        let zero = b.c(0.0);
        let one = b.c(1.0);
        let i = b.create(zero, one);
        let il = b.complex_mul(i, lhs, fmf);
        let ril = b.complex_add(rhs, il, fmf);
        let d = b.complex_div(ril, sq, fmf);
        let l = b.complex_log(d, fmf);
        let neg_one = b.c(-1.0);
        let ni = b.create(zero, neg_one);
        b.complex_mul(ni, l, fmf)
    }
}

impl Lowering for complex::AddOp<'_> {
    const NAME: &'static str = "complex.add";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (lr, rr) = (b.re(x[0]), b.re(x[1]));
        let re = b.add(lr, rr, fmf);
        let (li, ri) = (b.im(x[0]), b.im(x[1]));
        let im = b.add(li, ri, fmf);
        b.create(re, im)
    }
}

impl Lowering for complex::SubOp<'_> {
    const NAME: &'static str = "complex.sub";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (lr, rr) = (b.re(x[0]), b.re(x[1]));
        let re = b.sub(lr, rr, fmf);
        let (li, ri) = (b.im(x[0]), b.im(x[1]));
        let im = b.sub(li, ri, fmf);
        b.create(re, im)
    }
}

impl Lowering for complex::EqualOp<'_> {
    const NAME: &'static str = "complex.eq";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (lr, li, rr, ri) = (b.re(x[0]), b.im(x[0]), b.re(x[1]), b.im(x[1]));
        let (a, c) = (b.cmp(P::oeq, lr, rr, Fmf::NONE), b.cmp(P::oeq, li, ri, Fmf::NONE));
        let _ = fmf;
        b.and(a, c)
    }
}

impl Lowering for complex::NotEqualOp<'_> {
    const NAME: &'static str = "complex.neq";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (lr, li, rr, ri) = (b.re(x[0]), b.im(x[0]), b.re(x[1]), b.im(x[1]));
        let (a, c) = (b.cmp(P::une, lr, rr, Fmf::NONE), b.cmp(P::une, li, ri, Fmf::NONE));
        let _ = fmf;
        b.or(a, c)
    }
}

impl Lowering for complex::ConjOp<'_> {
    const NAME: &'static str = "complex.conj";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (re, im) = (b.re(x[0]), b.im(x[0]));
        let _ = fmf;
        let ni = b.neg(im, Fmf::NONE);
        b.create(re, ni)
    }
}

impl Lowering for complex::CosOp<'_> {
    const NAME: &'static str = "complex.cos";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        b.trig(x[0], fmf, true)
    }
}

impl Lowering for complex::SinOp<'_> {
    const NAME: &'static str = "complex.sin";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        b.trig(x[0], fmf, false)
    }
}

impl Lowering for complex::ExpOp<'_> {
    const NAME: &'static str = "complex.exp";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (re, im) = (b.re(x[0]), b.im(x[0]));
        let zero = b.c(0.0);
        let half = b.c(0.5);
        let inf = b.inf(false);
        let exp = b.m(FloatOp::Exp, re, fmf);
        let t = b.mul(re, half, fmf);
        let eh = b.m(FloatOp::Exp, t, fmf);
        let cos = b.m(FloatOp::Cos, im, fmf);
        let sin = b.m(FloatOp::Sin, im, fmf);
        let ei = b.cmp(P::oeq, exp, inf, fmf);
        let yz = b.cmp(P::oeq, im, zero, Fmf::NONE);
        let rn = b.mul(exp, cos, fmf);
        let t = b.mul(eh, cos, fmf);
        let ro = b.mul(t, eh, fmf);
        let r = b.select(ei, ro, rn);
        let in_ = b.mul(exp, sin, fmf);
        let t = b.mul(eh, sin, fmf);
        let io = b.mul(t, eh, fmf);
        let inz = b.select(ei, io, in_);
        let i = b.select(yz, zero, inz);
        b.create(r, i)
    }
}

impl Lowering for complex::Expm1Op<'_> {
    const NAME: &'static str = "complex.expm1";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (re, im) = (b.re(x[0]), b.im(x[0]));
        let zero = b.c(0.0);
        let one = b.c(1.0);
        let em1 = b.m(FloatOp::Expm1, re, fmf);
        let er = b.add(em1, one, fmf);
        let si = b.m(FloatOp::Sin, im, fmf);
        let neg_half = b.c(-0.5);
        let neg_one = b.c(-1.0);
        const K: [f64; 7] = [4.7377507964246204691685E-14, -1.1470284843425359765671E-11, 2.0876754287081521758361E-9, -2.7557319214999787979814E-7, 2.4801587301570552304991E-5, -1.3888888888888872993737E-3, 4.1666666666666666609054E-2];
        let cos = b.m(FloatOp::Cos, im, fmf);
        let large = b.add(cos, neg_one, fmf);
        let p2 = b.mul(im, im, fmf);
        let p4 = b.mul(p2, p2, fmf);
        let poly = b.poly(p2, &K, fmf);
        let a = b.mul(p4, poly, fmf);
        let c = b.mul(neg_half, p2, fmf);
        let small = b.add(a, c, Fmf::NONE);
        let pi4 = b.c(0.61685);
        let cond = b.cmp(P::oge, p2, pi4, fmf);
        let cm1 = b.select(cond, large, small);
        let ci = b.add(cm1, one, fmf);
        let t = b.mul(em1, ci, fmf);
        let r = b.add(t, cm1, fmf);
        let iz = b.cmp(P::oeq, im, zero, fmf);
        let t = b.mul(er, si, fmf);
        let i = b.select(iz, zero, t);
        b.create(r, i)
    }
}

impl Lowering for complex::LogOp<'_> {
    const NAME: &'static str = "complex.log";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let abs = b.complex_abs(x[0], fmf);
        let r = b.m(FloatOp::Log, abs, fmf);
        let (re, im) = (b.re(x[0]), b.im(x[0]));
        let i = b.f(FloatOp::Atan2, &[im, re], fmf);
        b.create(r, i)
    }
}

impl Lowering for complex::Log1pOp<'_> {
    const NAME: &'static str = "complex.log1p";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (re, im) = (b.re(x[0]), b.im(x[0]));
        let half = b.c(0.5);
        let one = b.c(1.0);
        let rp1 = b.add(re, one, fmf);
        let arp1 = b.m(FloatOp::Abs, rp1, fmf);
        let ai = b.m(FloatOp::Abs, im, fmf);
        let max = b.f(FloatOp::Maximum, &[arp1, ai], fmf);
        let min = b.f(FloatOp::Minimum, &[arp1, ai], fmf);
        let use_re = b.cmp(P::ogt, rp1, ai, fmf);
        let mm1 = b.sub(max, one, fmf);
        let m = b.select(use_re, re, mm1);
        let f2 = fmf.without_nan_inf();
        let ratio = b.div(min, max, f2);
        let lm = b.m(FloatOp::Log1p, m, fmf);
        let t = b.mul(ratio, ratio, f2);
        let ls = b.m(FloatOp::Log1p, t, f2);
        let t = b.mul(half, ls, f2);
        let r = b.add(t, lm, f2);
        let nan = b.cmp(P::uno, r, r, f2);
        let rr = b.select(nan, min, r);
        let i = b.f(FloatOp::Atan2, &[im, rp1], fmf);
        b.create(rr, i)
    }
}

impl Lowering for complex::MulOp<'_> {
    const NAME: &'static str = "complex.mul";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (lr, li, rr, ri) = (b.re(x[0]), b.im(x[0]), b.re(x[1]), b.im(x[1]));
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
}

impl Lowering for complex::NegOp<'_> {
    const NAME: &'static str = "complex.neg";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (re, im) = (b.re(x[0]), b.im(x[0]));
        let _ = fmf;
        let (nr, ni) = (b.neg(re, Fmf::NONE), b.neg(im, Fmf::NONE));
        b.create(nr, ni)
    }
}

impl Lowering for complex::SignOp<'_> {
    const NAME: &'static str = "complex.sign";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (re, im) = (b.re(x[0]), b.im(x[0]));
        let zero = b.c(0.0);
        let (a, c) = (b.cmp(P::oeq, re, zero, Fmf::NONE), b.cmp(P::oeq, im, zero, Fmf::NONE));
        let z = b.and(a, c);
        let abs = b.complex_abs(x[0], fmf);
        let (rs, is) = (b.div(re, abs, fmf), b.div(im, abs, fmf));
        let s = b.create(rs, is);
        b.select(z, x[0], s)
    }
}

impl Lowering for complex::SqrtOp<'_> {
    const NAME: &'static str = "complex.sqrt";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let zero = b.c(0.0);
        let half = b.c(0.5);
        let (re, im) = (b.re(x[0]), b.im(x[0]));
        let abs = b.abs(re, im, fmf, AbsFn::Sqrt);
        let arg = b.f(FloatOp::Atan2, &[im, re], fmf);
        let sa = b.mul(arg, half, fmf);
        let cos = b.m(FloatOp::Cos, sa, fmf);
        let sin = b.m(FloatOp::Sin, sa, fmf);
        let sz = b.cmp(P::oeq, sin, zero, fmf);
        let mut r = b.mul(abs, cos, fmf);
        let t = b.mul(abs, sin, fmf);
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
            let t = b.and(rni, ain);
            r = b.select(t, zero, r);
            let t = b.or(aii, ri);
            r = b.select(t, inf, r);
            let isi = b.f(FloatOp::CopySign, &[inf, im], fmf);
            let t = b.cmp(P::uno, abs, abs, Fmf::NONE);
            i = b.select(t, nan, i);
            let t = b.or(aii, rni);
            i = b.select(t, isi, i);
        }
        let z = b.cmp(P::oeq, abs, zero, fmf);
        r = b.select(z, zero, r);
        i = b.select(z, zero, i);
        b.create(r, i)
    }
}

impl Lowering for complex::TanOp<'_> {
    const NAME: &'static str = "complex.tan";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        b.tan_tanh(x[0], fmf, true)
    }
}

impl Lowering for complex::TanhOp<'_> {
    const NAME: &'static str = "complex.tanh";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        b.tan_tanh(x[0], fmf, false)
    }
}

impl Lowering for complex::PowiOp<'_> {
    const NAME: &'static str = "complex.powi";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let fe = b.sitofp(x[1]);
        let zero = b.c(0.0);
        let ce = b.create(fe, zero);
        b.complex_pow(x[0], ce, fmf)
    }
}

impl Lowering for complex::PowOp<'_> {
    const NAME: &'static str = "complex.pow";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (c, d) = (b.re(x[1]), b.im(x[1]));
        b.pow(x[0], c, d, fmf)
    }
}

impl Lowering for complex::RsqrtOp<'_> {
    const NAME: &'static str = "complex.rsqrt";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let zero = b.c(0.0);
        let inf = b.inf(false);
        let neg_half = b.c(-0.5);
        let nan = b.nan();
        let (re, im) = (b.re(x[0]), b.im(x[0]));
        let abs = b.abs(re, im, fmf, AbsFn::Rsqrt);
        let arg = b.f(FloatOp::Atan2, &[im, re], fmf);
        let ra = b.mul(arg, neg_half, fmf);
        let cos = b.m(FloatOp::Cos, ra, fmf);
        let sin = b.m(FloatOp::Sin, ra, fmf);
        let mut r = b.mul(abs, cos, fmf);
        let mut i = b.mul(abs, sin, fmf);
        if !fmf.finite() {
            let neg_one = b.c(-1.0);
            let rsz = b.f(FloatOp::CopySign, &[zero, re], fmf);
            let isz = b.f(FloatOp::CopySign, &[zero, im], fmf);
            let nisz = b.mul(neg_one, isz, fmf);
            let ar = b.m(FloatOp::Abs, re, fmf);
            let ai = b.m(FloatOp::Abs, im, fmf);
            let aii = b.cmp(P::oeq, ai, inf, fmf);
            let rn = b.cmp(P::uno, re, re, fmf);
            let ri = b.cmp(P::oeq, ar, inf, fmf);
            let t = b.and(aii, rn);
            let z = b.or(t, ri);
            r = b.select(z, rsz, r);
            i = b.select(z, nisz, i);
        }
        let (a, c) = (b.cmp(P::oeq, re, zero, fmf), b.cmp(P::oeq, im, zero, fmf));
        let z = b.and(a, c);
        r = b.select(z, inf, r);
        i = b.select(z, nan, i);
        b.create(r, i)
    }
}

/// `complex.div` by range reduction (`complex-range=improved`, upstream's default)
pub struct DivImproved;

/// `complex.div` by the algebraic formula (`complex-range=basic` / `none`)
pub struct DivBasic;

impl Lowering for DivImproved {
    const NAME: &'static str = "complex.div improved";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (lr, li, rr, ri) = (b.re(x[0]), b.im(x[0]), b.re(x[1]), b.im(x[1]));
        let (re, im) = b.div_range_reduction(lr, li, rr, ri, fmf);
        b.create(re, im)
    }
}

impl Lowering for DivBasic {
    const NAME: &'static str = "complex.div basic";

    fn lower<'c, 'r, 'a, O: ComplexStdRegistry<'a>, F: Flavor<'a, O>>(b: &mut Cx<'c, 'r, 'a, O, F>, x: &[ValueId], fmf: Fmf) -> ValueId {
        let (lr, li, rr, ri) = (b.re(x[0]), b.im(x[0]), b.re(x[1]), b.im(x[1]));
        let (re, im) = b.div_algebraic(lr, li, rr, ri, fmf);
        b.create(re, im)
    }
}

/// The pattern of op `T` lowered by `L` (the op's own lowering, or one of `complex.div`'s), its
/// scalar ops built by flavor `F`
pub struct ToStandard<T, L, F>(PhantomData<(T, L, F)>);

impl<'a, O: ComplexStdRegistry<'a> + Contains<T>, T, L: Lowering, F: Flavor<'a, O>> Pattern<'a, O> for ToStandard<T, L, F> {
    const NAME: &'static str = L::NAME;

    fn matches(op: &O) -> bool {
        Contains::<T>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let ssa = rw.ssa();
        let x: Vec<ValueId> = ssa.operands(op).to_vec();
        let Some(&first) = x.first() else { return false };
        let ct = ssa.value_type(first).clone();
        let fmf = Fmf::from(mlirformat::Registry::prop(ssa.op(op), "fastmath").as_ref());
        rw.set_before(op);
        let v = L::lower(&mut Cx::<O, F>::new(rw, ct), &x, fmf);
        rw.replace_op(op, &[v]);
        true
    }
}

/// Every pattern of the conversion, by arith and math
pub type ComplexToStandardPatterns<'a> = (ToStandard<complex::AbsOp<'a>, complex::AbsOp<'a>, Arith>, (ToStandard<complex::AngleOp<'a>, complex::AngleOp<'a>, Arith>, (ToStandard<complex::Atan2Op<'a>, complex::Atan2Op<'a>, Arith>, (ToStandard<complex::AddOp<'a>, complex::AddOp<'a>, Arith>, (ToStandard<complex::SubOp<'a>, complex::SubOp<'a>, Arith>, (ToStandard<complex::EqualOp<'a>, complex::EqualOp<'a>, Arith>, (ToStandard<complex::NotEqualOp<'a>, complex::NotEqualOp<'a>, Arith>, (ToStandard<complex::ConjOp<'a>, complex::ConjOp<'a>, Arith>, (ToStandard<complex::CosOp<'a>, complex::CosOp<'a>, Arith>, (ToStandard<complex::SinOp<'a>, complex::SinOp<'a>, Arith>, (ToStandard<complex::ExpOp<'a>, complex::ExpOp<'a>, Arith>, (ToStandard<complex::Expm1Op<'a>, complex::Expm1Op<'a>, Arith>, (ToStandard<complex::LogOp<'a>, complex::LogOp<'a>, Arith>, (ToStandard<complex::Log1pOp<'a>, complex::Log1pOp<'a>, Arith>, (ToStandard<complex::MulOp<'a>, complex::MulOp<'a>, Arith>, (ToStandard<complex::NegOp<'a>, complex::NegOp<'a>, Arith>, (ToStandard<complex::SignOp<'a>, complex::SignOp<'a>, Arith>, (ToStandard<complex::SqrtOp<'a>, complex::SqrtOp<'a>, Arith>, (ToStandard<complex::TanOp<'a>, complex::TanOp<'a>, Arith>, (ToStandard<complex::TanhOp<'a>, complex::TanhOp<'a>, Arith>, (ToStandard<complex::PowiOp<'a>, complex::PowiOp<'a>, Arith>, (ToStandard<complex::PowOp<'a>, complex::PowOp<'a>, Arith>, (ToStandard<complex::RsqrtOp<'a>, complex::RsqrtOp<'a>, Arith>, (ToStandard<complex::DivOp<'a>, DivImproved, Arith>, (ToStandard<complex::DivOp<'a>, DivBasic, Arith>, ())))))))))))))))))))))))));

/// `convert-complex-to-standard`; its option `complex-range` (`improved`, `basic`, `none`) picks
/// how `complex.div` lowers. Nothing is illegal to its target (arith, math, `complex.create` /
/// `.re` / `.im` legal): an op it cannot lower stays.
pub struct ConvertComplexToStandard;

impl<'a, O: ComplexStdRegistry<'a> + Contains<complex::AngleOp<'a>> + Contains<complex::Atan2Op<'a>> + Contains<complex::SubOp<'a>> + Contains<complex::EqualOp<'a>> + Contains<complex::NotEqualOp<'a>> + Contains<complex::ConjOp<'a>> + Contains<complex::CosOp<'a>> + Contains<complex::SinOp<'a>> + Contains<complex::ExpOp<'a>> + Contains<complex::Expm1Op<'a>> + Contains<complex::Log1pOp<'a>> + Contains<complex::NegOp<'a>> + Contains<complex::SignOp<'a>> + Contains<complex::TanOp<'a>> + Contains<complex::TanhOp<'a>> + Contains<complex::PowiOp<'a>> + Contains<complex::RsqrtOp<'a>>, X: Executor + Sync> Pass<'a, O, X> for ConvertComplexToStandard {
    const NAME: &'static str = "convert-complex-to-standard";
    const OPTIONS: &'static [&'static str] = &["complex-range"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let improved = match options.get("complex-range") {
            None | Some("improved") => true,
            Some("basic" | "none") => false,
            Some(other) => return Err(mlircontext::Error(alloc::format!("invalid complex-range: {other}"))),
        };
        let drop = if improved { DivBasic::NAME } else { DivImproved::NAME };
        let patterns: Selection<'a, O, ComplexToStandardPatterns<'a>> = Selection::filtered(|n| n != drop);
        apply_partial_conversion::<O, _, (IsOp<complex::AbsOp<'a>>, (IsOp<complex::AngleOp<'a>>, (IsOp<complex::Atan2Op<'a>>, (IsOp<complex::AddOp<'a>>, (IsOp<complex::SubOp<'a>>, (IsOp<complex::EqualOp<'a>>, (IsOp<complex::NotEqualOp<'a>>, (IsOp<complex::ConjOp<'a>>, (IsOp<complex::CosOp<'a>>, (IsOp<complex::SinOp<'a>>, (IsOp<complex::ExpOp<'a>>, (IsOp<complex::Expm1Op<'a>>, (IsOp<complex::LogOp<'a>>, (IsOp<complex::Log1pOp<'a>>, (IsOp<complex::MulOp<'a>>, (IsOp<complex::NegOp<'a>>, (IsOp<complex::SignOp<'a>>, (IsOp<complex::SqrtOp<'a>>, (IsOp<complex::TanOp<'a>>, (IsOp<complex::TanhOp<'a>>, (IsOp<complex::PowiOp<'a>>, (IsOp<complex::PowOp<'a>>, (IsOp<complex::RsqrtOp<'a>>, (IsOp<complex::DivOp<'a>>, ())))))))))))))))))))))))), ()>(ssa, op, &patterns)
    }
}
