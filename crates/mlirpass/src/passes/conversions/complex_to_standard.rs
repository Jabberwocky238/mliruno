//! `ComplexToStandard`：complex 的运算 → arith / math 的实部、虚部运算（MLIR 的 `-convert-complex-to-standard`，
//! `Conversion/ComplexToStandard/ComplexToStandard.cpp` 与 `ComplexCommon/DivisionConverter.cpp`）。
//!
//! `complex.create` / `re` / `im` 保留（合法）；规则新建的 complex op（`log` 里的 `abs`、`atan2` 里的 `mul` / `div` …）
//! 接着转换（同 MLIR 驱动递归合法化新 op）。部分转换：没有规则的 complex op（`constant`、`bitcast`）原样留着。
//! `div` 按选项 `complex-range` 用 Smith 的范围缩放（`improved`，本 pass 的缺省，与 complex-to-llvm 不同）或代数公式（`basic` / `none`）。
//! op 的创建顺序与上游一致，输出逐行对得上。

use alloc::vec::Vec;

use mlircontext::{ApFloat, ApInt, Attribute, Const, FloatKind, IntoStatic, OpId, Scalar, Str, Ty, Type, ValueId};
use mlirformat::dialects::arith::{self, CmpFPredicate};
use mlirformat::dialects::{complex, math};
use mlirformat::{Exec, SsaCfg};

use super::{ComplexRange, Lowering};
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// complex → arith / math
pub struct ComplexToStandard {
    lowering: Lowering,
}

impl Default for ComplexToStandard {
    fn default() -> Self {
        Self::new(ComplexRange::Improved)
    }
}

impl ComplexToStandard {
    /// `range` 是除法用的算法
    pub fn new(range: ComplexRange) -> Self {
        let mut rules = RuleTable::new();
        rules.add(Abs).add(Angle).add(Atan2).add(Add).add(Sub).add(Equal).add(NotEqual).add(Conj).add(Cos).add(Exp).add(Expm1);
        rules.add(Log1p).add(Log).add(Mul).add(Neg).add(Sign).add(Sin).add(Sqrt).add(Tan).add(Tanh).add(Powi).add(Pow).add(Rsqrt);
        rules.add(Div(range));
        Self { lowering: Lowering::partial(rules, &["complex"]) }
    }
}

impl Pass for ComplexToStandard {
    fn name(&self) -> &str {
        "convert-complex-to-standard"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        self.lowering.run(self.name(), cx, ssa, op, exec)
    }
}

// ---------------------------------------------------------------- 快速数学标志

/// `arith.fastmath` 的各位，按 MLIR 打印的次序
const FLAGS: [&str; 7] = ["reassoc", "nnan", "ninf", "nsz", "arcp", "contract", "afn"];
const NNAN: u8 = 1 << 1;
const NINF: u8 = 1 << 2;
const CONTRACT: u8 = 1 << 5;
const FAST: u8 = 0x7f;

/// 快速数学标志（`None` 即 `<none>`）
#[derive(Clone, Default)]
struct Fm(Option<Attribute<'static>>);

impl Fm {
    fn of(a: &Option<Attribute<'_>>) -> Self {
        let f = Fm(a.clone().map(IntoStatic::into_static));
        if f.bits() == 0 { Fm(None) } else { f }
    }

    fn body(&self) -> Option<&str> {
        let Some(Attribute::Extended { ext, .. }) = &self.0 else { return None };
        ext.body.as_deref()
    }

    fn bits(&self) -> u8 {
        let Some(body) = self.body() else { return 0 };
        body.split(|c: char| !c.is_ascii_alphanumeric()).fold(0, |acc, w| match w {
            "fast" => FAST,
            w => acc | FLAGS.iter().position(|f| *f == w).map_or(0, |i| 1 << i),
        })
    }

    fn has(&self, bits: u8) -> bool {
        self.bits() & bits == bits
    }

    /// 去掉 `nnan`、`ninf`（下面的算法要靠 NaN 与无穷才对）
    fn without_nan_inf(&self) -> Self {
        let bits = self.bits() & !(NNAN | NINF);
        let Some(Attribute::Extended { ext, ty }) = &self.0 else { return Fm(None) };
        if bits == 0 {
            return Fm(None);
        }
        let words: Vec<&str> = if bits == FAST { alloc::vec!["fast"] } else { FLAGS.iter().enumerate().filter(|(i, _)| bits & (1 << i) != 0).map(|(_, f)| *f).collect() };
        let mut ext = ext.clone();
        ext.body = Some(Str::from(alloc::format!("<{}>", words.join(","))));
        Fm(Some(Attribute::Extended { ext, ty: ty.clone() }))
    }
}

// ---------------------------------------------------------------- 辅助

/// 在被转换的 op 之前建 op；`ety` 是复数的元素类型
struct Emit<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    at: OpId,
    ety: Type<'static>,
}

impl<'r, 's, 'a> Emit<'r, 's, 'a> {
    /// `ty` 是复数类型（取它的元素类型）
    fn new(rw: &'r mut Rewriter<'s, 'a>, at: OpId, ty: &Type<'_>) -> Option<Self> {
        let Type::Complex(e) = ty else { return None };
        let ety = (**e).clone().into_static();
        matches!(ety, Type::Float(_)).then_some(Self { rw, at, ety })
    }

    fn kind(&self) -> FloatKind {
        let Type::Float(k) = self.ety else { unreachable!("复数的元素类型是浮点") };
        k
    }

    fn ty(&self, v: ValueId) -> Type<'static> {
        self.rw.ssa().value(v).ty().clone().into_static()
    }

    /// 驻留类型（complex op 的结果字段存句柄）
    fn h(&self, t: &Type<'_>) -> Ty {
        self.rw.ssa().interners().legacy_ty(t)
    }

    fn v<T: mlircontext::Op<'a>>(&mut self, t: &T) -> ValueId {
        self.rw.create_value(t, self.at)
    }

    fn done(self, v: ValueId) -> bool {
        self.rw.replace(self.at, &[v]);
        true
    }

    fn done_create(mut self, ty: &Type<'static>, re: ValueId, im: ValueId) -> bool {
        let c = self.create(ty, re, im);
        self.done(c)
    }

    fn re(&mut self, c: ValueId) -> ValueId {
        let real = self.h(&self.ety);
        self.v(&complex::ReOp { complex: c, real, ..Default::default() })
    }

    fn im(&mut self, c: ValueId) -> ValueId {
        let imaginary = self.h(&self.ety);
        self.v(&complex::ImOp { complex: c, imaginary, ..Default::default() })
    }

    fn create(&mut self, ty: &Type<'static>, real: ValueId, imaginary: ValueId) -> ValueId {
        let complex = self.h(ty);
        self.v(&complex::CreateOp { real, imaginary, complex, ..Default::default() })
    }

    fn cst_ap(&mut self, x: ApFloat) -> ValueId {
        let ty = self.ety.clone();
        self.v(&arith::Constant { value: Attribute::from(Const::scalar(Scalar::Float(x), ty.clone())), result: self.rw.ssa().interners().legacy_ty(&ty), ..Default::default() })
    }

    fn cst(&mut self, x: f64) -> ValueId {
        let k = self.kind();
        self.cst_ap(ApFloat::from_f64(k, x).expect("支持的浮点格式"))
    }

    fn nan(&mut self) -> ValueId {
        let k = self.kind();
        self.cst_ap(ApFloat::nan(k))
    }

    fn true_i1(&mut self) -> ValueId {
        self.v(&arith::Constant { value: Attribute::from(Const::int(ApInt::new(1, 1), Type::I1)), result: Ty::I1, ..Default::default() })
    }

    fn addf(&mut self, lhs: ValueId, rhs: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::AddF { lhs, rhs, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn subf(&mut self, lhs: ValueId, rhs: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::SubF { lhs, rhs, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn mulf(&mut self, lhs: ValueId, rhs: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::MulF { lhs, rhs, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn divf(&mut self, lhs: ValueId, rhs: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::DivF { lhs, rhs, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn negf(&mut self, operand: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(operand);
        self.v(&arith::NegF { operand, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn maxf(&mut self, lhs: ValueId, rhs: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::MaximumF { lhs, rhs, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn minf(&mut self, lhs: ValueId, rhs: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::MinimumF { lhs, rhs, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn fma(&mut self, a: ValueId, b: ValueId, c: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(a);
        self.v(&math::FmaOp { a, b, c, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn absf(&mut self, operand: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(operand);
        self.v(&math::AbsF { operand, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn exp(&mut self, operand: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(operand);
        self.v(&math::ExpOp { operand, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn expm1(&mut self, operand: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(operand);
        self.v(&math::ExpM1Op { operand, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn log(&mut self, operand: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(operand);
        self.v(&math::LogOp { operand, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn log1p(&mut self, operand: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(operand);
        self.v(&math::Log1pOp { operand, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn sqrt(&mut self, operand: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(operand);
        self.v(&math::SqrtOp { operand, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn rsqrt(&mut self, operand: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(operand);
        self.v(&math::RsqrtOp { operand, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn sin(&mut self, operand: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(operand);
        self.v(&math::SinOp { operand, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn cos(&mut self, operand: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(operand);
        self.v(&math::CosOp { operand, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn atan2(&mut self, lhs: ValueId, rhs: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(lhs);
        self.v(&math::Atan2Op { lhs, rhs, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn powf(&mut self, lhs: ValueId, rhs: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(lhs);
        self.v(&math::PowFOp { lhs, rhs, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn copysign(&mut self, lhs: ValueId, rhs: ValueId, fm: &Fm) -> ValueId {
        let result = self.ty(lhs);
        self.v(&math::CopySignOp { lhs, rhs, fastmath: fm.0.clone(), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    fn cmpf(&mut self, predicate: CmpFPredicate, lhs: ValueId, rhs: ValueId, fm: &Fm) -> ValueId {
        self.v(&arith::CmpF { predicate, lhs, rhs, fastmath: fm.0.clone(), result: Ty::I1, ..Default::default() })
    }

    fn andi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.v(&arith::AndI { lhs, rhs, result: Ty::I1, ..Default::default() })
    }

    fn ori(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.v(&arith::OrI { lhs, rhs, result: Ty::I1, ..Default::default() })
    }

    fn xori(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.v(&arith::XOrI { lhs, rhs, result: Ty::I1, ..Default::default() })
    }

    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> ValueId {
        let result = self.ty(true_value);
        self.v(&arith::Select { condition, true_value, false_value, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() })
    }

    // complex 的 op（之后接着转换）

    fn c_abs(&mut self, c: ValueId, fm: &Fm) -> ValueId {
        let result = self.h(&self.ety);
        self.v(&complex::AbsOp { complex: c, fastmath: fm.0.clone(), result, ..Default::default() })
    }

    fn c_mul(&mut self, ty: &Type<'static>, lhs: ValueId, rhs: ValueId, fm: &Fm) -> ValueId {
        let result = self.h(ty);
        self.v(&complex::MulOp { lhs, rhs, fastmath: fm.0.clone(), result, ..Default::default() })
    }

    fn c_add(&mut self, ty: &Type<'static>, lhs: ValueId, rhs: ValueId, fm: &Fm) -> ValueId {
        let result = self.h(ty);
        self.v(&complex::AddOp { lhs, rhs, fastmath: fm.0.clone(), result, ..Default::default() })
    }

    /// 绝对值 `|re + i·im|`，或它的平方根、平方根的倒数（上游 `computeAbs`）
    fn abs(&mut self, real: ValueId, imag: ValueId, fm: &Fm, f: AbsFn) -> ValueId {
        let one = self.cst(1.0);
        let abs_real = self.absf(real, fm);
        let abs_imag = self.absf(imag, fm);
        let mut max = self.maxf(abs_real, abs_imag, fm);
        let mut min = self.minf(abs_real, abs_imag, fm);
        let f2 = fm.without_nan_inf();
        let ratio = self.divf(min, max, &f2);
        let ratio_sq = self.mulf(ratio, ratio, &f2);
        let mut ratio_sq_plus_one = self.addf(ratio_sq, one, &f2);
        if f == AbsFn::Rsqrt {
            ratio_sq_plus_one = self.rsqrt(ratio_sq_plus_one, &f2);
            min = self.rsqrt(min, &f2);
            max = self.rsqrt(max, &f2);
        }
        let result = if f == AbsFn::Sqrt {
            let quarter = self.cst(0.25);
            let sqrt = self.sqrt(max, &f2);
            let p025 = self.powf(ratio_sq_plus_one, quarter, &f2);
            self.mulf(sqrt, p025, &f2)
        } else {
            let sqrt = self.sqrt(ratio_sq_plus_one, &f2);
            self.mulf(max, sqrt, &f2)
        };
        let is_nan = self.cmpf(CmpFPredicate::uno, result, result, &f2);
        self.select(is_nan, min, result)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AbsFn {
    Abs,
    Sqrt,
    Rsqrt,
}

// ---------------------------------------------------------------- 规则

struct Abs;

impl<'a> Rule<'a> for Abs {
    type Root = complex::AbsOp;

    fn rewrite(&self, r: &complex::AbsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.complex).ty().clone();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let fm = Fm::of(&r.fastmath);
        let real = e.re(r.complex);
        let imag = e.im(r.complex);
        let abs = e.abs(real, imag, &fm, AbsFn::Abs);
        e.done(abs)
    }
}

/// `atan2(y, x) = -i · log((x + i·y) / sqrt(x² + y²))`
struct Atan2;

impl<'a> Rule<'a> for Atan2 {
    type Root = complex::Atan2Op;

    fn rewrite(&self, r: &complex::Atan2Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().interners().legacy_type(r.result).clone();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let fm = Fm::of(&r.fastmath);
        let (lhs, rhs) = (r.lhs, r.rhs);
        let rhs_sq = e.c_mul(&ty, rhs, rhs, &fm);
        let lhs_sq = e.c_mul(&ty, lhs, lhs, &fm);
        let sum = e.c_add(&ty, rhs_sq, lhs_sq, &fm);
        let res_ty = e.h(&ty);
        let sqrt = e.v(&complex::SqrtOp { complex: sum, fastmath: fm.0.clone(), result: res_ty, ..Default::default() });
        let zero = e.cst(0.0);
        let one = e.cst(1.0);
        let i = e.create(&ty, zero, one);
        let i_lhs = e.c_mul(&ty, i, lhs, &fm);
        let rhs_plus = e.c_add(&ty, rhs, i_lhs, &fm);
        let res_ty = e.h(&ty);
        let div = e.v(&complex::DivOp { lhs: rhs_plus, rhs: sqrt, fastmath: fm.0.clone(), result: res_ty, ..Default::default() });
        let res_ty = e.h(&ty);
        let log = e.v(&complex::LogOp { complex: div, fastmath: fm.0.clone(), result: res_ty, ..Default::default() });
        let neg_one = e.cst(-1.0);
        let neg_i = e.create(&ty, zero, neg_one);
        let res = e.c_mul(&ty, neg_i, log, &fm);
        e.done(res)
    }
}

/// `eq` / `neq`：实部、虚部各比较，再合（`eq` 用与、`neq` 用或）
fn compare(rw: &mut Rewriter<'_, '_>, op: OpId, lhs: ValueId, rhs: ValueId, eq: bool) -> bool {
    let ty = rw.ssa().value(lhs).ty().clone();
    let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
    let none = Fm::default();
    let real_lhs = e.re(lhs);
    let imag_lhs = e.im(lhs);
    let real_rhs = e.re(rhs);
    let imag_rhs = e.im(rhs);
    let p = if eq { CmpFPredicate::oeq } else { CmpFPredicate::une };
    let real = e.cmpf(p, real_lhs, real_rhs, &none);
    let imag = e.cmpf(p, imag_lhs, imag_rhs, &none);
    let res = if eq { e.andi(real, imag) } else { e.ori(real, imag) };
    e.done(res)
}

struct Equal;

impl<'a> Rule<'a> for Equal {
    type Root = complex::EqualOp;

    fn rewrite(&self, r: &complex::EqualOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        compare(rw, op, r.lhs, r.rhs, true)
    }
}

struct NotEqual;

impl<'a> Rule<'a> for NotEqual {
    type Root = complex::NotEqualOp;

    fn rewrite(&self, r: &complex::NotEqualOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        compare(rw, op, r.lhs, r.rhs, false)
    }
}

/// `add` / `sub`：实部、虚部各算
fn binary(rw: &mut Rewriter<'_, '_>, op: OpId, lhs: ValueId, rhs: ValueId, fastmath: &Option<Attribute<'_>>, add: bool) -> bool {
    let ty = rw.ssa().value(lhs).ty().clone().into_static();
    let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
    let fm = Fm::of(fastmath);
    let real_lhs = e.re(lhs);
    let real_rhs = e.re(rhs);
    let real = if add { e.addf(real_lhs, real_rhs, &fm) } else { e.subf(real_lhs, real_rhs, &fm) };
    let imag_lhs = e.im(lhs);
    let imag_rhs = e.im(rhs);
    let imag = if add { e.addf(imag_lhs, imag_rhs, &fm) } else { e.subf(imag_lhs, imag_rhs, &fm) };
    e.done_create(&ty, real, imag)
}

struct Add;

impl<'a> Rule<'a> for Add {
    type Root = complex::AddOp;

    fn rewrite(&self, r: &complex::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, r.lhs, r.rhs, &r.fastmath, true)
    }
}

struct Sub;

impl<'a> Rule<'a> for Sub {
    type Root = complex::SubOp;

    fn rewrite(&self, r: &complex::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary(rw, op, r.lhs, r.rhs, &r.fastmath, false)
    }
}

/// `sin` / `cos`：`t = exp(y)`，用 `0.5·t`、`0.5/t`、`sin x`、`cos x` 组合
fn trigonometric(rw: &mut Rewriter<'_, '_>, op: OpId, c: ValueId, fastmath: &Option<Attribute<'_>>, is_cos: bool) -> bool {
    let ty = rw.ssa().value(c).ty().clone().into_static();
    let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
    let fm = Fm::of(fastmath);
    let real = e.re(c);
    let imag = e.im(c);
    let half = e.cst(0.5);
    let exp = e.exp(imag, &fm);
    let scaled = e.mulf(half, exp, &fm);
    let reciprocal = e.divf(half, exp, &fm);
    let sin = e.sin(real, &fm);
    let cos = e.cos(real, &fm);
    let (re, im) = if is_cos {
        let sum = e.addf(reciprocal, scaled, &fm);
        let re = e.mulf(sum, cos, &fm);
        let diff = e.subf(reciprocal, scaled, &fm);
        (re, e.mulf(diff, sin, &fm))
    } else {
        let sum = e.addf(scaled, reciprocal, &fm);
        let re = e.mulf(sum, sin, &fm);
        let diff = e.subf(scaled, reciprocal, &fm);
        (re, e.mulf(diff, cos, &fm))
    };
    e.done_create(&ty, re, im)
}

struct Cos;

impl<'a> Rule<'a> for Cos {
    type Root = complex::CosOp;

    fn rewrite(&self, r: &complex::CosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        trigonometric(rw, op, r.complex, &r.fastmath, true)
    }
}

struct Sin;

impl<'a> Rule<'a> for Sin {
    type Root = complex::SinOp;

    fn rewrite(&self, r: &complex::SinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        trigonometric(rw, op, r.complex, &r.fastmath, false)
    }
}

struct Div(ComplexRange);

impl<'a> Rule<'a> for Div {
    type Root = complex::DivOp;

    fn rewrite(&self, r: &complex::DivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.lhs).ty().clone().into_static();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let fm = Fm::of(&r.fastmath);
        let lhs_re = e.re(r.lhs);
        let lhs_im = e.im(r.lhs);
        let rhs_re = e.re(r.rhs);
        let rhs_im = e.im(r.rhs);
        let (re, im) = if self.0 == ComplexRange::Improved {
            div_range_reduction(&mut e, lhs_re, lhs_im, rhs_re, rhs_im, &fm)
        } else {
            div_algebraic(&mut e, lhs_re, lhs_im, rhs_re, rhs_im, &fm)
        };
        e.done_create(&ty, re, im)
    }
}

/// 上游 `convertDivToStandardUsingAlgebraic`
fn div_algebraic(e: &mut Emit<'_, '_, '_>, lhs_re: ValueId, lhs_im: ValueId, rhs_re: ValueId, rhs_im: ValueId, fm: &Fm) -> (ValueId, ValueId) {
    let a = e.mulf(rhs_re, rhs_re, fm);
    let b = e.mulf(rhs_im, rhs_im, fm);
    let sq_norm = e.addf(a, b, fm);
    let a = e.mulf(lhs_re, rhs_re, fm);
    let b = e.mulf(lhs_im, rhs_im, fm);
    let real_num = e.addf(a, b, fm);
    let a = e.mulf(lhs_im, rhs_re, fm);
    let b = e.mulf(lhs_re, rhs_im, fm);
    let imag_num = e.subf(a, b, fm);
    let re = e.divf(real_num, sq_norm, fm);
    let im = e.divf(imag_num, sq_norm, fm);
    (re, im)
}

/// 上游 `convertDivToStandardUsingRangeReduction`（Smith 算法，加零、无穷、NaN 的特殊情形）
fn div_range_reduction(e: &mut Emit<'_, '_, '_>, lhs_re: ValueId, lhs_im: ValueId, rhs_re: ValueId, rhs_im: ValueId, fm: &Fm) -> (ValueId, ValueId) {
    let none = Fm::default();
    let ratio1 = e.divf(rhs_re, rhs_im, fm);
    let t = e.mulf(ratio1, rhs_re, fm);
    let denom1 = e.addf(rhs_im, t, fm);
    let t = e.mulf(lhs_re, ratio1, fm);
    let real_num1 = e.addf(t, lhs_im, fm);
    let real1 = e.divf(real_num1, denom1, fm);
    let t = e.mulf(lhs_im, ratio1, fm);
    let imag_num1 = e.subf(t, lhs_re, fm);
    let imag1 = e.divf(imag_num1, denom1, fm);

    let ratio2 = e.divf(rhs_im, rhs_re, fm);
    let t = e.mulf(ratio2, rhs_im, fm);
    let denom2 = e.addf(rhs_re, t, fm);
    let t = e.mulf(lhs_im, ratio2, fm);
    let real_num2 = e.addf(lhs_re, t, fm);
    let real2 = e.divf(real_num2, denom2, fm);
    let t = e.mulf(lhs_re, ratio2, fm);
    let imag_num2 = e.subf(lhs_im, t, fm);
    let imag2 = e.divf(imag_num2, denom2, fm);

    // 情形 1：分母为零，分子至多一个 NaN
    let zero = e.cst(0.0);
    let rhs_real_abs = e.absf(rhs_re, fm);
    let rhs_real_zero = e.cmpf(CmpFPredicate::oeq, rhs_real_abs, zero, &none);
    let rhs_imag_abs = e.absf(rhs_im, fm);
    let rhs_imag_zero = e.cmpf(CmpFPredicate::oeq, rhs_imag_abs, zero, &none);
    let lhs_real_not_nan = e.cmpf(CmpFPredicate::ord, lhs_re, zero, &none);
    let lhs_imag_not_nan = e.cmpf(CmpFPredicate::ord, lhs_im, zero, &none);
    let lhs_not_nan = e.ori(lhs_real_not_nan, lhs_imag_not_nan);
    let both_zero = e.andi(rhs_real_zero, rhs_imag_zero);
    let result_inf = e.andi(lhs_not_nan, both_zero);
    let inf = e.cst(f64::INFINITY);
    let inf_sign = e.copysign(inf, rhs_re, &none);
    let inf_real = e.mulf(inf_sign, lhs_re, fm);
    let inf_imag = e.mulf(inf_sign, lhs_im, fm);

    // 情形 2：分子无穷、分母有限
    let rhs_real_finite = e.cmpf(CmpFPredicate::one, rhs_real_abs, inf, &none);
    let rhs_imag_finite = e.cmpf(CmpFPredicate::one, rhs_imag_abs, inf, &none);
    let rhs_finite = e.andi(rhs_real_finite, rhs_imag_finite);
    let lhs_real_abs = e.absf(lhs_re, fm);
    let lhs_real_inf = e.cmpf(CmpFPredicate::oeq, lhs_real_abs, inf, &none);
    let lhs_imag_abs = e.absf(lhs_im, fm);
    let lhs_imag_inf = e.cmpf(CmpFPredicate::oeq, lhs_imag_abs, inf, &none);
    let lhs_inf = e.ori(lhs_real_inf, lhs_imag_inf);
    let inf_num_finite_denom = e.andi(lhs_inf, rhs_finite);
    let one = e.cst(1.0);
    let s = e.select(lhs_real_inf, one, zero);
    let lhs_real_sign = e.copysign(s, lhs_re, &none);
    let s = e.select(lhs_imag_inf, one, zero);
    let lhs_imag_sign = e.copysign(s, lhs_im, &none);
    let a = e.mulf(lhs_real_sign, rhs_re, fm);
    let b = e.mulf(lhs_imag_sign, rhs_im, fm);
    let t = e.addf(a, b, fm);
    let real3 = e.mulf(inf, t, fm);
    let a = e.mulf(lhs_real_sign, rhs_im, fm);
    let b = e.mulf(lhs_imag_sign, rhs_re, fm);
    let t = e.subf(b, a, fm);
    let imag3 = e.mulf(inf, t, fm);

    // 情形 3：分子有限、分母无穷
    let lhs_real_finite = e.cmpf(CmpFPredicate::one, lhs_real_abs, inf, &none);
    let lhs_imag_finite = e.cmpf(CmpFPredicate::one, lhs_imag_abs, inf, &none);
    let lhs_finite = e.andi(lhs_real_finite, lhs_imag_finite);
    let rhs_real_inf = e.cmpf(CmpFPredicate::oeq, rhs_real_abs, inf, &none);
    let rhs_imag_inf = e.cmpf(CmpFPredicate::oeq, rhs_imag_abs, inf, &none);
    let rhs_inf = e.ori(rhs_real_inf, rhs_imag_inf);
    let finite_num_inf_denom = e.andi(lhs_finite, rhs_inf);
    let s = e.select(rhs_real_inf, one, zero);
    let rhs_real_sign = e.copysign(s, rhs_re, &none);
    let s = e.select(rhs_imag_inf, one, zero);
    let rhs_imag_sign = e.copysign(s, rhs_im, &none);
    let a = e.mulf(lhs_re, rhs_real_sign, fm);
    let b = e.mulf(lhs_im, rhs_imag_sign, fm);
    let t = e.addf(a, b, fm);
    let real4 = e.mulf(zero, t, fm);
    let a = e.mulf(lhs_im, rhs_real_sign, fm);
    let b = e.mulf(lhs_re, rhs_imag_sign, fm);
    let t = e.subf(a, b, fm);
    let imag4 = e.mulf(zero, t, fm);

    let real_smaller = e.cmpf(CmpFPredicate::olt, rhs_real_abs, rhs_imag_abs, &none);
    let real5 = e.select(real_smaller, real1, real2);
    let imag5 = e.select(real_smaller, imag1, imag2);
    let real_case3 = e.select(finite_num_inf_denom, real4, real5);
    let imag_case3 = e.select(finite_num_inf_denom, imag4, imag5);
    let real_case2 = e.select(inf_num_finite_denom, real3, real_case3);
    let imag_case2 = e.select(inf_num_finite_denom, imag3, imag_case3);
    let real_case1 = e.select(result_inf, inf_real, real_case2);
    let imag_case1 = e.select(result_inf, inf_imag, imag_case2);

    let real_nan = e.cmpf(CmpFPredicate::uno, real5, zero, &none);
    let imag_nan = e.cmpf(CmpFPredicate::uno, imag5, zero, &none);
    let is_nan = e.andi(real_nan, imag_nan);
    let re = e.select(is_nan, real_case1, real5);
    let im = e.select(is_nan, imag_case1, imag5);
    (re, im)
}

/// `exp(x + iy) = exp(x)·(cos y + i·sin y)`；`exp(x)` 溢出时用 `exp(x/2)²`，`y == 0` 时虚部给 0
struct Exp;

impl<'a> Rule<'a> for Exp {
    type Root = complex::ExpOp;

    fn rewrite(&self, r: &complex::ExpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.complex).ty().clone().into_static();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let fm = Fm::of(&r.fastmath);
        let none = Fm::default();
        let x = e.re(r.complex);
        let y = e.im(r.complex);
        let zero = e.cst(0.0);
        let half = e.cst(0.5);
        let inf = e.cst(f64::INFINITY);
        let exp = e.exp(x, &fm);
        let x_half = e.mulf(x, half, &fm);
        let exp_half = e.exp(x_half, &fm);
        let cos = e.cos(y, &fm);
        let sin = e.sin(y, &fm);
        let exp_is_inf = e.cmpf(CmpFPredicate::oeq, exp, inf, &fm);
        let y_is_zero = e.cmpf(CmpFPredicate::oeq, y, zero, &none);
        let real_normal = e.mulf(exp, cos, &fm);
        let t = e.mulf(exp_half, cos, &fm);
        let real_overflow = e.mulf(t, exp_half, &fm);
        let re = e.select(exp_is_inf, real_overflow, real_normal);
        let imag_normal = e.mulf(exp, sin, &fm);
        let t = e.mulf(exp_half, sin, &fm);
        let imag_overflow = e.mulf(t, exp_half, &fm);
        let imag_non_zero = e.select(exp_is_inf, imag_overflow, imag_normal);
        let im = e.select(y_is_zero, zero, imag_non_zero);
        e.done_create(&ty, re, im)
    }
}

/// `expm1(a + bi) = (expm1(a)·cos b + cosm1(b)) + i·e^a·sin b`
struct Expm1;

impl<'a> Rule<'a> for Expm1 {
    type Root = complex::Expm1Op;

    fn rewrite(&self, r: &complex::Expm1Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().interners().legacy_type(r.result).clone();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let fm = Fm::of(&r.fastmath);
        let real = e.re(r.complex);
        let imag = e.im(r.complex);
        let zero = e.cst(0.0);
        let one = e.cst(1.0);
        let expm1_real = e.expm1(real, &fm);
        let exp_real = e.addf(expm1_real, one, &fm);
        let sin_imag = e.sin(imag, &fm);
        let cosm1_imag = cosm1(&mut e, imag, &fm);
        let cos_imag = e.addf(cosm1_imag, one, &fm);
        let t = e.mulf(expm1_real, cos_imag, &fm);
        let re = e.addf(t, cosm1_imag, &fm);
        let imag_is_zero = e.cmpf(CmpFPredicate::oeq, imag, zero, &fm);
        let t = e.mulf(exp_real, sin_imag, &fm);
        let im = e.select(imag_is_zero, zero, t);
        e.done_create(&ty, re, im)
    }
}

/// `cos(x) - 1`：小参数用 cephes 的多项式
fn cosm1(e: &mut Emit<'_, '_, '_>, arg: ValueId, fm: &Fm) -> ValueId {
    const COEFFS: [f64; 7] = [
        4.7377507964246204691685E-14,
        -1.1470284843425359765671E-11,
        2.0876754287081521758361E-9,
        -2.7557319214999787979814E-7,
        2.4801587301570552304991E-5,
        -1.3888888888888872993737E-3,
        4.1666666666666666609054E-2,
    ];
    let neg_half = e.cst(-0.5);
    let neg_one = e.cst(-1.0);
    let cos = e.cos(arg, fm);
    let for_large = e.addf(cos, neg_one, fm);
    let p2 = e.mulf(arg, arg, fm);
    let p4 = e.mulf(p2, p2, fm);
    let mut poly = e.cst(COEFFS[0]);
    for c in &COEFFS[1..] {
        let k = e.cst(*c);
        poly = e.fma(poly, p2, k, fm);
    }
    let a = e.mulf(p4, poly, fm);
    let b = e.mulf(neg_half, p2, fm);
    let for_small = e.addf(a, b, &Fm::default());
    let pi_over_4_sq = e.cst(0.61685);
    let cond = e.cmpf(CmpFPredicate::oge, p2, pi_over_4_sq, fm);
    e.select(cond, for_large, for_small)
}

/// `log(z) = log|z| + i·atan2(im, re)`
struct Log;

impl<'a> Rule<'a> for Log {
    type Root = complex::LogOp;

    fn rewrite(&self, r: &complex::LogOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.complex).ty().clone().into_static();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let fm = Fm::of(&r.fastmath);
        let abs = e.c_abs(r.complex, &fm);
        let re = e.log(abs, &fm);
        let real = e.re(r.complex);
        let imag = e.im(r.complex);
        let im = e.atan2(imag, real, &fm);
        e.done_create(&ty, re, im)
    }
}

struct Log1p;

impl<'a> Rule<'a> for Log1p {
    type Root = complex::Log1pOp;

    fn rewrite(&self, r: &complex::Log1pOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.complex).ty().clone().into_static();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let fm = Fm::of(&r.fastmath);
        let real = e.re(r.complex);
        let imag = e.im(r.complex);
        let half = e.cst(0.5);
        let one = e.cst(1.0);
        let real_plus_one = e.addf(real, one, &fm);
        let abs_real_plus_one = e.absf(real_plus_one, &fm);
        let abs_imag = e.absf(imag, &fm);
        let max_abs = e.maxf(abs_real_plus_one, abs_imag, &fm);
        let min_abs = e.minf(abs_real_plus_one, abs_imag, &fm);
        let use_real = e.cmpf(CmpFPredicate::ogt, real_plus_one, abs_imag, &fm);
        let max_minus_one = e.subf(max_abs, one, &fm);
        let max_abs_minus_one = e.select(use_real, real, max_minus_one);
        let f2 = fm.without_nan_inf();
        let ratio = e.divf(min_abs, max_abs, &f2);
        let log_max = e.log1p(max_abs_minus_one, &fm);
        let t = e.mulf(ratio, ratio, &f2);
        let log_sqrt = e.log1p(t, &f2);
        let t = e.mulf(half, log_sqrt, &f2);
        let rr = e.addf(t, log_max, &f2);
        let is_nan = e.cmpf(CmpFPredicate::uno, rr, rr, &f2);
        let re = e.select(is_nan, min_abs, rr);
        let im = e.atan2(imag, real_plus_one, &fm);
        e.done_create(&ty, re, im)
    }
}

/// `mul`：带 `contract` 时用 `fma`
struct Mul;

impl<'a> Rule<'a> for Mul {
    type Root = complex::MulOp;

    fn rewrite(&self, r: &complex::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.lhs).ty().clone().into_static();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let fm = Fm::of(&r.fastmath);
        let lhs_re = e.re(r.lhs);
        let lhs_im = e.im(r.lhs);
        let rhs_re = e.re(r.rhs);
        let rhs_im = e.im(r.rhs);
        let (re, im) = if fm.has(CONTRACT) {
            let ii = e.mulf(lhs_im, rhs_im, &fm);
            let neg = e.negf(ii, &fm);
            let re = e.fma(lhs_re, rhs_re, neg, &fm);
            let ir = e.mulf(lhs_im, rhs_re, &fm);
            (re, e.fma(lhs_re, rhs_im, ir, &fm))
        } else {
            let rr = e.mulf(lhs_re, rhs_re, &fm);
            let ii = e.mulf(lhs_im, rhs_im, &fm);
            let ir = e.mulf(lhs_im, rhs_re, &fm);
            let ri = e.mulf(lhs_re, rhs_im, &fm);
            let re = e.subf(rr, ii, &fm);
            (re, e.addf(ir, ri, &fm))
        };
        e.done_create(&ty, re, im)
    }
}

struct Neg;

impl<'a> Rule<'a> for Neg {
    type Root = complex::NegOp;

    fn rewrite(&self, r: &complex::NegOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.complex).ty().clone().into_static();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let none = Fm::default();
        let real = e.re(r.complex);
        let imag = e.im(r.complex);
        let re = e.negf(real, &none);
        let im = e.negf(imag, &none);
        e.done_create(&ty, re, im)
    }
}

struct Conj;

impl<'a> Rule<'a> for Conj {
    type Root = complex::ConjOp;

    fn rewrite(&self, r: &complex::ConjOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.complex).ty().clone().into_static();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let real = e.re(r.complex);
        let imag = e.im(r.complex);
        let im = e.negf(imag, &Fm::default());
        e.done_create(&ty, real, im)
    }
}

/// 平方根（ACM 算法 363717），零、无穷、NaN 另判
struct Sqrt;

impl<'a> Rule<'a> for Sqrt {
    type Root = complex::SqrtOp;

    fn rewrite(&self, r: &complex::SqrtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().interners().legacy_type(r.result).clone();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let fm = Fm::of(&r.fastmath);
        let none = Fm::default();
        let zero = e.cst(0.0);
        let half = e.cst(0.5);
        let real = e.re(r.complex);
        let imag = e.im(r.complex);
        let abs_sqrt = e.abs(real, imag, &fm, AbsFn::Sqrt);
        let arg = e.atan2(imag, real, &fm);
        let sqrt_arg = e.mulf(arg, half, &fm);
        let cos = e.cos(sqrt_arg, &fm);
        let sin = e.sin(sqrt_arg, &fm);
        let sin_is_zero = e.cmpf(CmpFPredicate::oeq, sin, zero, &fm);
        let mut re = e.mulf(abs_sqrt, cos, &fm);
        let t = e.mulf(abs_sqrt, sin, &fm);
        let mut im = e.select(sin_is_zero, zero, t);
        if !fm.has(NNAN | NINF) {
            let inf = e.cst(f64::INFINITY);
            let neg_inf = e.cst(f64::NEG_INFINITY);
            let nan = e.nan();
            let abs_imag = e.absf(imag, &fm);
            let abs_imag_inf = e.cmpf(CmpFPredicate::oeq, abs_imag, inf, &fm);
            let abs_imag_not_inf = e.cmpf(CmpFPredicate::one, abs_imag, inf, &fm);
            let real_inf = e.cmpf(CmpFPredicate::oeq, real, inf, &fm);
            let real_neg_inf = e.cmpf(CmpFPredicate::oeq, real, neg_inf, &fm);
            let c = e.andi(real_neg_inf, abs_imag_not_inf);
            re = e.select(c, zero, re);
            let c = e.ori(abs_imag_inf, real_inf);
            re = e.select(c, inf, re);
            let imag_sign_inf = e.copysign(inf, imag, &fm);
            let c = e.cmpf(CmpFPredicate::uno, abs_sqrt, abs_sqrt, &none);
            im = e.select(c, nan, im);
            let c = e.ori(abs_imag_inf, real_neg_inf);
            im = e.select(c, imag_sign_inf, im);
        }
        let is_zero = e.cmpf(CmpFPredicate::oeq, abs_sqrt, zero, &fm);
        let re = e.select(is_zero, zero, re);
        let im = e.select(is_zero, zero, im);
        e.done_create(&ty, re, im)
    }
}

/// `sign(z) = z / |z|`，`z == 0` 时原样
struct Sign;

impl<'a> Rule<'a> for Sign {
    type Root = complex::SignOp;

    fn rewrite(&self, r: &complex::SignOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.complex).ty().clone().into_static();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let fm = Fm::of(&r.fastmath);
        let none = Fm::default();
        let real = e.re(r.complex);
        let imag = e.im(r.complex);
        let zero = e.cst(0.0);
        let real_zero = e.cmpf(CmpFPredicate::oeq, real, zero, &none);
        let imag_zero = e.cmpf(CmpFPredicate::oeq, imag, zero, &none);
        let is_zero = e.andi(real_zero, imag_zero);
        let abs = e.c_abs(r.complex, &fm);
        let real_sign = e.divf(real, abs, &fm);
        let imag_sign = e.divf(imag, abs, &fm);
        let sign = e.create(&ty, real_sign, imag_sign);
        let res = e.select(is_zero, r.complex, sign);
        e.done(res)
    }
}

/// `tanh`；`tan(x + yi) = -i·tanh(-y + xi)`
fn tan_tanh(rw: &mut Rewriter<'_, '_>, op: OpId, c: ValueId, fastmath: &Option<Attribute<'_>>, is_tan: bool) -> bool {
    let ty = rw.ssa().value(c).ty().clone().into_static();
    let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
    let fm = Fm::of(fastmath);
    let mut real = e.re(c);
    let mut imag = e.im(c);
    let neg_one = e.cst(-1.0);
    if is_tan {
        core::mem::swap(&mut real, &mut imag);
        real = e.mulf(real, neg_one, &fm);
    }
    let inf = e.cst(f64::INFINITY);
    let four = e.cst(4.0);
    let two_real = e.addf(real, real, &fm);
    let neg_two_real = e.mulf(neg_one, two_real, &fm);
    let e1 = e.expm1(two_real, &fm);
    let e2 = e.expm1(neg_two_real, &fm);
    let real_num = e.subf(e1, e2, &fm);
    let cos_imag = e.cos(imag, &fm);
    let cos_imag_sq = e.mulf(cos_imag, cos_imag, &fm);
    let two_cos = e.mulf(cos_imag_sq, four, &fm);
    let sin_imag = e.sin(imag, &fm);
    let t = e.mulf(cos_imag, sin_imag, &fm);
    let imag_num = e.mulf(four, t, &fm);
    let exp_sum = e.addf(e1, e2, &fm);
    let denom = e.addf(exp_sum, two_cos, &fm);
    let is_inf = e.cmpf(CmpFPredicate::oeq, exp_sum, inf, &fm);
    let real_limit = e.copysign(neg_one, real, &fm);
    let t = e.divf(real_num, denom, &fm);
    let mut re = e.select(is_inf, real_limit, t);
    let mut im = e.divf(imag_num, denom, &fm);
    if !fm.has(NNAN | NINF) {
        let abs_real = e.absf(real, &fm);
        let zero = e.cst(0.0);
        let nan = e.nan();
        let abs_real_inf = e.cmpf(CmpFPredicate::oeq, abs_real, inf, &fm);
        let imag_zero = e.cmpf(CmpFPredicate::oeq, imag, zero, &fm);
        let t = e.true_i1();
        let abs_real_not_inf = e.xori(abs_real_inf, t);
        let imag_num_nan = e.cmpf(CmpFPredicate::uno, imag_num, imag_num, &fm);
        let real_nan = e.andi(imag_num_nan, abs_real_not_inf);
        let t = e.andi(abs_real_inf, imag_num_nan);
        let imag_is_zero = e.ori(imag_zero, t);
        re = e.select(real_nan, nan, re);
        im = e.select(imag_is_zero, zero, im);
    }
    if is_tan {
        core::mem::swap(&mut re, &mut im);
        im = e.mulf(im, neg_one, &fm);
    }
    e.done_create(&ty, re, im)
}

struct Tan;

impl<'a> Rule<'a> for Tan {
    type Root = complex::TanOp;

    fn rewrite(&self, r: &complex::TanOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        tan_tanh(rw, op, r.complex, &r.fastmath, true)
    }
}

struct Tanh;

impl<'a> Rule<'a> for Tanh {
    type Root = complex::TanhOp;

    fn rewrite(&self, r: &complex::TanhOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        tan_tanh(rw, op, r.complex, &r.fastmath, false)
    }
}

/// `(a + bi)^(c + di) = |z|^c · exp(-d·arg z) · (cos q + i·sin q)`，`q = c·arg z + d·ln|z|`；特殊情形照 Kahan
fn pow(e: &mut Emit<'_, '_, '_>, ty: &Type<'static>, lhs: ValueId, c: ValueId, d: ValueId, fm: &Fm) -> ValueId {
    let a = e.re(lhs);
    let b = e.im(lhs);
    let abs = e.c_abs(lhs, fm);
    let abs_to_c = e.powf(abs, c, fm);
    let neg_d = e.negf(d, fm);
    let arg = e.atan2(b, a, fm);
    let t = e.mulf(neg_d, arg, fm);
    let exp = e.exp(t, fm);
    let coeff = e.mulf(abs_to_c, exp, fm);
    let ln_abs = e.log(abs, fm);
    let c_arg = e.mulf(c, arg, fm);
    let d_ln = e.mulf(d, ln_abs, fm);
    let q = e.addf(c_arg, d_ln, fm);
    let cos_q = e.cos(q, fm);
    let sin_q = e.sin(q, fm);
    let inf = e.cst(f64::INFINITY);
    let zero = e.cst(0.0);
    let one = e.cst(1.0);
    let c_one = e.create(ty, one, zero);
    let c_zero = e.create(ty, zero, zero);
    let c_inf = e.create(ty, inf, zero);

    // 情形 0：0^c 在 c > 0 时为 0，0^0 = 1
    let abs_zero = e.cmpf(CmpFPredicate::oeq, abs, zero, fm);
    let d_zero = e.cmpf(CmpFPredicate::oeq, d, zero, fm);
    let c_is_zero = e.cmpf(CmpFPredicate::oeq, c, zero, fm);
    let b_zero = e.cmpf(CmpFPredicate::oeq, b, zero, fm);
    let zero_le_c = e.cmpf(CmpFPredicate::ole, zero, c, fm);
    let coeff_cos = e.mulf(coeff, cos_q, fm);
    let coeff_sin = e.mulf(coeff, sin_q, fm);
    let one_or_zero = e.select(c_is_zero, c_one, c_zero);
    let general = e.create(ty, coeff_cos, coeff_sin);
    let t = e.andi(abs_zero, d_zero);
    let t = e.andi(t, zero_le_c);
    let cut0 = e.select(t, one_or_zero, general);
    // 情形 1：x^0 = 1
    let rhs_zero = e.andi(c_is_zero, d_zero);
    let cut1 = e.select(rhs_zero, c_one, cut0);
    // 情形 2：1^w = 1
    let t = e.cmpf(CmpFPredicate::oeq, a, one, fm);
    let lhs_one = e.andi(t, b_zero);
    let cut2 = e.select(lhs_one, c_one, cut1);
    // 情形 3：inf^c = inf，c > 0
    let t = e.cmpf(CmpFPredicate::oeq, a, inf, fm);
    let lhs_inf = e.andi(t, b_zero);
    let t = e.cmpf(CmpFPredicate::ogt, c, zero, fm);
    let rhs_gt0 = e.andi(d_zero, t);
    let t = e.andi(lhs_inf, rhs_gt0);
    let cut3 = e.select(t, c_inf, cut2);
    // 情形 4：inf^c = 0，c < 0
    let t = e.cmpf(CmpFPredicate::olt, c, zero, fm);
    let rhs_lt0 = e.andi(d_zero, t);
    let t = e.andi(lhs_inf, rhs_lt0);
    e.select(t, c_zero, cut3)
}

struct Pow;

impl<'a> Rule<'a> for Pow {
    type Root = complex::PowOp;

    fn rewrite(&self, r: &complex::PowOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.lhs).ty().clone().into_static();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let fm = Fm::of(&r.fastmath);
        let c = e.re(r.rhs);
        let d = e.im(r.rhs);
        let res = pow(&mut e, &ty, r.lhs, c, d, &fm);
        e.done(res)
    }
}

/// `powi(z, n) = pow(z, sitofp(n) + 0i)`
struct Powi;

impl<'a> Rule<'a> for Powi {
    type Root = complex::PowiOp;

    fn rewrite(&self, r: &complex::PowiOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().interners().legacy_type(r.result).clone();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let out = e.ety.clone();
        let exponent = e.v(&arith::SIToFP { input: r.rhs, out: e.rw.ssa().interners().legacy_ty(&out), ..Default::default() });
        let zero = e.cst(0.0);
        let complex_exponent = e.create(&ty, exponent, zero);
        let res_ty = e.h(&ty);
        let res = e.v(&complex::PowOp { lhs: r.lhs, rhs: complex_exponent, fastmath: r.fastmath.clone(), result: res_ty, ..Default::default() });
        e.done(res)
    }
}

struct Rsqrt;

impl<'a> Rule<'a> for Rsqrt {
    type Root = complex::RsqrtOp;

    fn rewrite(&self, r: &complex::RsqrtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.complex).ty().clone().into_static();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let fm = Fm::of(&r.fastmath);
        let zero = e.cst(0.0);
        let inf = e.cst(f64::INFINITY);
        let neg_half = e.cst(-0.5);
        let nan = e.nan();
        let real = e.re(r.complex);
        let imag = e.im(r.complex);
        let abs_rsqrt = e.abs(real, imag, &fm, AbsFn::Rsqrt);
        let arg = e.atan2(imag, real, &fm);
        let rsqrt_arg = e.mulf(arg, neg_half, &fm);
        let cos = e.cos(rsqrt_arg, &fm);
        let sin = e.sin(rsqrt_arg, &fm);
        let mut re = e.mulf(abs_rsqrt, cos, &fm);
        let mut im = e.mulf(abs_rsqrt, sin, &fm);
        if !fm.has(NNAN | NINF) {
            let neg_one = e.cst(-1.0);
            let real_signed_zero = e.copysign(zero, real, &fm);
            let imag_signed_zero = e.copysign(zero, imag, &fm);
            let neg_imag_signed_zero = e.mulf(neg_one, imag_signed_zero, &fm);
            let abs_real = e.absf(real, &fm);
            let abs_imag = e.absf(imag, &fm);
            let abs_imag_inf = e.cmpf(CmpFPredicate::oeq, abs_imag, inf, &fm);
            let real_nan = e.cmpf(CmpFPredicate::uno, real, real, &fm);
            let real_inf = e.cmpf(CmpFPredicate::oeq, abs_real, inf, &fm);
            let nan_inf = e.andi(abs_imag_inf, real_nan);
            let is_zero = e.ori(nan_inf, real_inf);
            re = e.select(is_zero, real_signed_zero, re);
            im = e.select(is_zero, neg_imag_signed_zero, im);
        }
        let real_zero = e.cmpf(CmpFPredicate::oeq, real, zero, &fm);
        let imag_zero = e.cmpf(CmpFPredicate::oeq, imag, zero, &fm);
        let is_zero = e.andi(real_zero, imag_zero);
        let re = e.select(is_zero, inf, re);
        let im = e.select(is_zero, nan, im);
        e.done_create(&ty, re, im)
    }
}

/// `angle(z) = atan2(im, re)`
struct Angle;

impl<'a> Rule<'a> for Angle {
    type Root = complex::AngleOp;

    fn rewrite(&self, r: &complex::AngleOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.complex).ty().clone().into_static();
        let Some(mut e) = Emit::new(rw, op, &ty) else { return false };
        let fm = Fm::of(&r.fastmath);
        let real = e.re(r.complex);
        let imag = e.im(r.complex);
        let res = e.atan2(imag, real, &fm);
        e.done(res)
    }
}

