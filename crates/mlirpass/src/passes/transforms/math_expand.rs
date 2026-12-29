//! `MathExpandOps`：把 math 的 op 展开成更基本的 arith / math op（MLIR 的 `-math-expand-ops`，`Math/Transforms/ExpandOps.cpp`）。
//!
//! - 双曲函数 → `exp` / `log` / `sqrt`；`tan` → `sin / cos`；`exp2` → `exp(x·ln2)`；`rsqrt` → `1 / sqrt`；`fma` → 乘加
//! - `ceil`、`round`（f32）、`roundeven` 用整数位运算；`ctlz` 二分；`fpowi` 常量指数逐次平方，否则转 `powf`；
//!   `powf` 的若干常量指数特判，否则 `exp(b·log a)`；`clampf` → `minimumf` + `maximumf`
//! - 动态形状的张量用标量常量 + `tensor.dim` + `tensor.splat` 铺开；无秩的不展开
//!
//! 选项 `ops` 只展开列出的 op（写助记符，如 `sinh,acosh`），空表示全部。规则交给贪心驱动（折叠、常量去重）。
//! op 的创建顺序与上游一致，输出逐行对得上。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, FloatKind, OpId, Ty, TypeData, ValueId};
use mlirformat::{ApFloat, ApInt, Const, Scalar};
use mlirformat::dialects::arith::{self, CmpFPredicate, CmpIPredicate};
use mlirformat::dialects::{math, tensor};
use StaticSingleAssignment;

use super::Canonicalize;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

pub struct MathExpandOps {
    driver: Canonicalize,
}

impl Default for MathExpandOps {
    fn default() -> Self {
        Self::new(&[])
    }
}

impl MathExpandOps {
    /// `ops` 为空时展开全部
    pub fn new(ops: &[&str]) -> Self {
        let on = |name: &str| ops.is_empty() || ops.contains(&name);
        let mut rules = RuleTable::new();
        if on("ctlz") {
            rules.add(Ctlz);
        }
        if on("sinh") {
            rules.add(Sinh);
        }
        if on("cosh") {
            rules.add(Cosh);
        }
        if on("tan") {
            rules.add(Tan);
        }
        if on("tanh") {
            rules.add(Tanh);
        }
        if on("asinh") {
            rules.add(Asinh);
        }
        if on("acosh") {
            rules.add(Acosh);
        }
        if on("atanh") {
            rules.add(Atanh);
        }
        if on("fma") {
            rules.add(Fma);
        }
        if on("ceil") {
            rules.add(Ceil);
        }
        if on("exp2") {
            rules.add(Exp2);
        }
        if on("powf") {
            rules.add(PowF);
        }
        if on("fpowi") {
            rules.add(FPowI);
        }
        if on("round") {
            rules.add(Round);
        }
        if on("roundeven") {
            rules.add(RoundEven);
        }
        if on("rsqrt") {
            rules.add(Rsqrt);
        }
        if on("clampf") {
            rules.add(ClampF);
        }
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl Pass for MathExpandOps {
    fn name(&self) -> &str {
        "math-expand-ops"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, root, exec)
    }
}

// ---------------------------------------------------------------- 辅助

/// 无秩的张量（`tensor<*xf32>`）：`tensor.splat` 要有秩，不展开
fn unranked(ty: Ty) -> bool {
    ty.shaped().is_some_and(|s| s.shape.is_none())
}

/// 动态形状（要靠 `tensor.dim` 铺常量）
fn dynamic(ty: Ty) -> bool {
    ty.shape().is_some_and(|s| s.iter().any(|d| matches!(d, Dim::Dynamic)))
}

/// 浮点格式的（位宽，尾数位数，指数偏置，NaN 是否编码为负零）；对应 LLVM 的 `fltSemantics`
fn float_layout(k: FloatKind) -> Option<(u32, u32, i64, bool)> {
    Some(match k {
        FloatKind::F16 => (16, 10, 15, false),
        FloatKind::BF16 => (16, 7, 127, false),
        FloatKind::TF32 => (19, 10, 127, false),
        FloatKind::F32 => (32, 23, 127, false),
        FloatKind::F64 => (64, 52, 1023, false),
        FloatKind::F8E5M2 => (8, 2, 15, false),
        FloatKind::F8E4M3 | FloatKind::F8E4M3FN => (8, 3, 7, false),
        FloatKind::F8E5M2FNUZ => (8, 2, 16, true),
        FloatKind::F8E4M3FNUZ => (8, 3, 8, true),
        FloatKind::F8E4M3B11FNUZ => (8, 3, 11, true),
        FloatKind::F8E3M4 => (8, 4, 3, false),
        FloatKind::F8E8M0FNU => (8, 0, 127, false),
        FloatKind::F4E2M1FN => (4, 1, 1, false),
        FloatKind::F6E2M3FN => (6, 3, 1, false),
        FloatKind::F6E3M2FN => (6, 2, 3, false),
        FloatKind::F80 | FloatKind::F128 => return None,
    })
}

/// 在被展开的 op 之前建 op
struct Emit<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    at: OpId,
}

impl<'r, 's, 'a> Emit<'r, 's, 'a> {
    fn new(rw: &'r mut Rewriter<'s, 'a>, at: OpId) -> Self {
        Self { rw, at }
    }

    fn ty(&self, v: ValueId) -> Ty {
        self.rw.ssa().value(v).ty().clone().into_static()
    }

    fn v<T: mlircontext::Op>(&mut self, t: &T) -> ValueId {
        self.rw.create_value(t, self.at)
    }

    fn done(self, v: ValueId) -> bool {
        self.rw.replace(self.at, &[v]);
        true
    }

    /// 类型为 `ty` 的常量 `s`：标量、静态形状的 splat，或动态形状时标量常量 + `tensor.dim`（取 `shape_ref`）+ `tensor.splat`
    fn splat(&mut self, ty: Ty, s: Scalar, shape_ref: Option<ValueId>) -> ValueId {
        let elem = ty.element_type().clone();
        if ty.shaped().is_none() {
            return self.v(&arith::Constant { value: Attribute::from(Const::scalar(s, elem.clone())), result: self.rw.ssa().cfg().interners().legacy_ty(&elem), ..Default::default() });
        }
        if !dynamic(ty) {
            return self.v(&arith::Constant { value: Attribute::from(Const::splat(s, ty.clone())), result: self.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() });
        }
        let scalar = self.v(&arith::Constant { value: Attribute::from(Const::scalar(s, elem.clone())), result: self.rw.ssa().cfg().interners().legacy_ty(&elem), ..Default::default() });
        let source = shape_ref.expect("动态形状的常量要有形状来源");
        let mut sizes = Vec::new();
        for (i, d) in ty.shape().unwrap_or(&[]).iter().enumerate() {
            if matches!(d, Dim::Dynamic) {
                let index = self.v(&arith::Constant { value: Attribute::from(Const::int(ApInt::new(64, i as i128), Ty::INDEX)), result: Ty::INDEX, ..Default::default() });
                sizes.push(self.v(&tensor::DimOp { source, index, result: Ty::INDEX, ..Default::default() }));
            }
        }
        self.v(&tensor::SplatOp { input: scalar, dynamic_sizes: sizes, aggregate: self.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() })
    }

    fn fconst(&mut self, ty: Ty, x: f64, shape_ref: Option<ValueId>) -> ValueId {
        let k = ty.elem_float_kind().expect("浮点类型");
        self.fconst_ap(ty, ApFloat::from_f64(k, x).expect("支持的浮点格式"), shape_ref)
    }

    fn fconst_ap(&mut self, ty: Ty, x: ApFloat, shape_ref: Option<ValueId>) -> ValueId {
        self.splat(ty, Scalar::Float(x), shape_ref)
    }

    fn iconst(&mut self, ty: Ty, x: i64, shape_ref: Option<ValueId>) -> ValueId {
        let w = ty.bit_width().expect("整数类型");
        self.splat(ty, Scalar::Int(ApInt::new(w, i128::from(x))), shape_ref)
    }

    fn i1(&self, v: ValueId) -> Ty {
        self.ty(v).with_element(Ty::I1)
    }

    fn addf(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::AddF { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn subf(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::SubF { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn mulf(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::MulF { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn divf(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::DivF { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn negf(&mut self, operand: ValueId) -> ValueId {
        let result = self.ty(operand);
        self.v(&arith::NegF { operand, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn exp(&mut self, operand: ValueId) -> ValueId {
        let result = self.ty(operand);
        self.v(&math::ExpOp { operand, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn log(&mut self, operand: ValueId) -> ValueId {
        let result = self.ty(operand);
        self.v(&math::LogOp { operand, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn sqrt(&mut self, operand: ValueId) -> ValueId {
        let result = self.ty(operand);
        self.v(&math::SqrtOp { operand, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn copysign(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.v(&math::CopySignOp { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn cmpf(&mut self, predicate: CmpFPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.i1(lhs);
        self.v(&arith::CmpF { predicate, lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn cmpi(&mut self, predicate: CmpIPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.i1(lhs);
        self.v(&arith::CmpI { predicate, lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> ValueId {
        let result = self.ty(true_value);
        self.v(&arith::Select { condition, true_value, false_value, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn andi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::AndI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn ori(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::OrI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn addi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::AddI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn subi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::SubI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn shli(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::ShLI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn shrui(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::ShRUI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn maxsi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::MaxSI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn minsi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.v(&arith::MinSI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() })
    }

    fn bitcast(&mut self, input: ValueId, out: Ty) -> ValueId {
        self.v(&arith::Bitcast { input, out: self.rw.ssa().cfg().interners().legacy_ty(&out), ..Default::default() })
    }

    /// `copysign(sitofp(fptosi(x)), x)`：向零取整（-0 的符号补回来）
    fn truncated(&mut self, x: ValueId) -> ValueId {
        let ty = self.ty(x);
        let i64t = ty.with_element(Ty::I64);
        let fixed = self.v(&arith::FPToSI { input: x, out: self.rw.ssa().cfg().interners().legacy_ty(&i64t), ..Default::default() });
        let fp = self.v(&arith::SIToFP { input: fixed, out: self.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() });
        self.copysign(fp, x)
    }
}

/// 常量 `v` 的标量或 splat 值（MLIR 的 `m_Constant` + `m_ConstantInt` / `m_ConstantFloat`）
fn constant_scalar(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<Scalar> {
    rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v)?.splat_value()
}

// ---------------------------------------------------------------- 规则

/// `sinh(x) = (exp(x) - exp(-x)) / 2`
struct Sinh;

impl<'a> Rule<'a> for Sinh {
    type Root = math::SinhOp;

    fn rewrite(&self, r: &math::SinhOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let x = r.operand;
        let mut e = Emit::new(rw, op);
        let ty = e.ty(x);
        if unranked(&ty) {
            return false;
        }
        let exp = e.exp(x);
        let neg = e.negf(x);
        let nexp = e.exp(neg);
        let sub = e.subf(exp, nexp);
        let half = e.fconst(&ty, 0.5, Some(x));
        let res = e.mulf(sub, half);
        e.done(res)
    }
}

/// `cosh(x) = (exp(x) + exp(-x)) / 2`
struct Cosh;

impl<'a> Rule<'a> for Cosh {
    type Root = math::CoshOp;

    fn rewrite(&self, r: &math::CoshOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let x = r.operand;
        let mut e = Emit::new(rw, op);
        let ty = e.ty(x);
        if unranked(&ty) {
            return false;
        }
        let exp = e.exp(x);
        let neg = e.negf(x);
        let nexp = e.exp(neg);
        let add = e.addf(exp, nexp);
        let half = e.fconst(&ty, 0.5, Some(x));
        let res = e.mulf(add, half);
        e.done(res)
    }
}

/// `tanh(x) = sign · (1 - exp(-2y)) / (1 + exp(-2y))`，`y = sign · x`、`sign = (x < 0) · -2 + 1`（避免溢出）
struct Tanh;

impl<'a> Rule<'a> for Tanh {
    type Root = math::TanhOp;

    fn rewrite(&self, r: &math::TanhOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let x = r.operand;
        let mut e = Emit::new(rw, op);
        let ty = e.ty(x);
        if unranked(&ty) {
            return false;
        }
        let zero = e.fconst(&ty, 0.0, Some(x));
        let one = e.fconst(&ty, 1.0, Some(x));
        let neg_two = e.fconst(&ty, -2.0, Some(x));
        let is_negative = e.cmpf(CmpFPredicate::olt, x, zero);
        let is_negative_f = e.v(&arith::UIToFP { input: is_negative, out: e.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() });
        let t = e.mulf(is_negative_f, neg_two);
        let sign = e.addf(t, one);
        let positive = e.mulf(sign, x);
        let neg_doubled = e.mulf(neg_two, positive);
        let exp2x = e.exp(neg_doubled);
        let dividend = e.subf(one, exp2x);
        let divisor = e.addf(one, exp2x);
        let positive_res = e.divf(dividend, divisor);
        let res = e.mulf(sign, positive_res);
        e.done(res)
    }
}

/// `tan(x) = sin(x) / cos(x)`
struct Tan;

impl<'a> Rule<'a> for Tan {
    type Root = math::TanOp;

    fn rewrite(&self, r: &math::TanOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let x = r.operand;
        let mut e = Emit::new(rw, op);
        let ty = e.ty(x);
        let sin = e.v(&math::SinOp { operand: x, result: e.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() });
        let cos = e.v(&math::CosOp { operand: x, result: e.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() });
        let div = e.divf(sin, cos);
        e.done(div)
    }
}

/// `asinh(x) = log(x + sqrt(x² + 1))`，`acosh(x) = log(x + sqrt(x² - 1))`
fn inverse_hyperbolic(rw: &mut Rewriter<'_, '_>, op: OpId, x: ValueId, c: f64) -> bool {
    let mut e = Emit::new(rw, op);
    let ty = e.ty(x);
    if unranked(&ty) {
        return false;
    }
    let k = e.fconst(&ty, c, Some(x));
    let fma = e.v(&math::FmaOp { a: x, b: x, c: k, result: e.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() });
    let sqrt = e.sqrt(fma);
    let add = e.addf(x, sqrt);
    let res = e.log(add);
    e.done(res)
}

struct Asinh;

impl<'a> Rule<'a> for Asinh {
    type Root = math::AsinhOp;

    fn rewrite(&self, r: &math::AsinhOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        inverse_hyperbolic(rw, op, r.operand, 1.0)
    }
}

struct Acosh;

impl<'a> Rule<'a> for Acosh {
    type Root = math::AcoshOp;

    fn rewrite(&self, r: &math::AcoshOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        inverse_hyperbolic(rw, op, r.operand, -1.0)
    }
}

/// `atanh(x) = log((1 + x) / (1 - x)) / 2`
struct Atanh;

impl<'a> Rule<'a> for Atanh {
    type Root = math::AtanhOp;

    fn rewrite(&self, r: &math::AtanhOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let x = r.operand;
        let mut e = Emit::new(rw, op);
        let ty = e.ty(x);
        if unranked(&ty) {
            return false;
        }
        let one = e.fconst(&ty, 1.0, Some(x));
        let add = e.addf(x, one);
        let neg = e.negf(x);
        let sub = e.addf(neg, one);
        let div = e.divf(add, sub);
        let log = e.log(div);
        let half = e.fconst(&ty, 0.5, Some(x));
        let res = e.mulf(log, half);
        e.done(res)
    }
}

/// `fma(a, b, c) = a · b + c`
struct Fma;

impl<'a> Rule<'a> for Fma {
    type Root = math::FmaOp;

    fn rewrite(&self, r: &math::FmaOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let mut e = Emit::new(rw, op);
        let mult = e.v(&arith::MulF { lhs: r.a, rhs: r.b, result: e.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() });
        let add = e.v(&arith::AddF { lhs: mult, rhs: r.c, result: e.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() });
        e.done(add)
    }
}

/// `ceil(x)`：`y = trunc(x)`，`x > y` 时加一；指数够大（已是整数）或特殊值时原样返回
struct Ceil;

impl<'a> Rule<'a> for Ceil {
    type Root = math::CeilOp;

    fn rewrite(&self, r: &math::CeilOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let x = r.operand;
        let mut e = Emit::new(rw, op);
        let ty = e.ty(x);
        if unranked(&ty) {
            return false;
        }
        let Some((width, mant, bias, nan_neg_zero)) = ty.elem_float_kind().and_then(float_layout) else { return false };
        let ity = ty.with_element(Type::int(width));
        let bits = e.bitcast(x, ity.clone());
        let mask = e.iconst(&ity, ((1u64 << (width - 1)) - 1) as i64, Some(x));
        let unsigned_bits = e.andi(bits, mask);
        let threshold = e.iconst(&ity, ((bias as u64 + u64::from(mant)) << mant) as i64, Some(x));
        let large = e.cmpi(CmpIPredicate::uge, unsigned_bits, threshold);
        let mut special = large;
        if nan_neg_zero {
            let neg_zero = e.iconst(&ity, (1u64 << (width - 1)) as i64, Some(x));
            let is_nan = e.cmpi(CmpIPredicate::eq, bits, neg_zero);
            special = e.ori(large, is_nan);
        }
        let fixed = e.truncated(x);
        let zero = e.fconst(&ty, 0.0, Some(x));
        let one = e.fconst(&ty, 1.0, Some(x));
        let gt = e.cmpf(CmpFPredicate::ogt, x, fixed);
        let incr = e.select(gt, one, zero);
        let add = e.addf(fixed, incr);
        let res = e.select(special, x, add);
        e.done(res)
    }
}

/// `fpowi(x, n)`：`n` 是常量时逐次平方相乘（负指数取倒数，结果为 ±0 时给 ±inf）；否则 `powf(x, sitofp(n))`
struct FPowI;

impl<'a> Rule<'a> for FPowI {
    type Root = math::FPowIOp;

    fn rewrite(&self, r: &math::FPowIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (mut base, power) = (r.lhs, r.rhs);
        let n = constant_scalar(rw, power).and_then(Scalar::int);
        let mut e = Emit::new(rw, op);
        let ty = e.ty(base);
        let Some(n) = n else {
            let fp = e.v(&arith::SIToFP { input: power, out: e.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() });
            let res = e.v(&math::PowFOp { lhs: base, rhs: fp, result: e.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() });
            return e.done(res);
        };
        if dynamic(&ty) {
            return false;
        }
        let Some(k) = ty.elem_float_kind() else { return false };
        let n = n.signed();
        let mut abs = n.unsigned_abs();
        let one = e.fconst(&ty, 1.0, None);
        let mut res = e.fconst(&ty, 1.0, None);
        while abs > 0 {
            if abs & 1 == 1 {
                res = e.mulf(base, res);
            }
            abs >>= 1;
            base = e.mulf(base, base);
        }
        if n < 0 {
            let (Some(zero), Some(neg_zero), Some(inf), Some(neg_inf)) =
                (ApFloat::from_f64(k, 0.0), ApFloat::from_f64(k, -0.0), ApFloat::from_f64(k, f64::INFINITY), ApFloat::from_f64(k, f64::NEG_INFINITY))
            else {
                return false;
            };
            let zero = e.fconst_ap(&ty, zero, None);
            let neg_zero = e.fconst_ap(&ty, neg_zero, None);
            let inf = e.fconst_ap(&ty, inf, None);
            let neg_inf = e.fconst_ap(&ty, neg_inf, None);
            let is_zero = e.cmpf(CmpFPredicate::oeq, res, zero);
            let is_neg_zero = e.cmpf(CmpFPredicate::oeq, res, neg_zero);
            res = e.divf(one, res);
            res = e.select(is_zero, inf, res);
            res = e.select(is_neg_zero, neg_inf, res);
        }
        e.done(res)
    }
}

/// `powf(a, b) = exp(b · log a)`；`b` 是常量 0、±1、±0.5、±2、3 时特判
struct PowF;

impl<'a> Rule<'a> for PowF {
    type Root = math::PowFOp;

    fn rewrite(&self, r: &math::PowFOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (a, b) = (r.lhs, r.rhs);
        let vb = constant_scalar(rw, b).and_then(Scalar::float);
        let mut e = Emit::new(rw, op);
        let ty = e.ty(a);
        if let Some(vb) = vb {
            let v = vb.to_f64();
            let needs_const = vb.is_zero() || v == -1.0 || v == -2.0;
            if needs_const && dynamic(&ty) {
                return false;
            }
            if vb.is_zero() {
                let one = e.fconst(&ty, 1.0, None);
                return e.done(one);
            }
            if v == 1.0 {
                return e.done(a);
            }
            if v == -1.0 {
                let one = e.fconst(&ty, 1.0, None);
                let div = e.divf(one, a);
                return e.done(div);
            }
            if v == 0.5 {
                let sqrt = e.sqrt(a);
                return e.done(sqrt);
            }
            if v == -0.5 {
                let rsqrt = e.v(&math::RsqrtOp { operand: a, result: e.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() });
                return e.done(rsqrt);
            }
            if v == 2.0 {
                let sq = e.mulf(a, a);
                return e.done(sq);
            }
            if v == -2.0 {
                let one = e.fconst(&ty, 1.0, None);
                let sq = e.mulf(a, a);
                let div = e.divf(one, sq);
                return e.done(div);
            }
            if v == 3.0 {
                let sq = e.mulf(a, a);
                let cube = e.mulf(sq, a);
                return e.done(cube);
            }
        }
        let log = e.log(a);
        let mult = e.mulf(b, log);
        let res = e.exp(mult);
        e.done(res)
    }
}

/// `exp2(x) = exp(x · ln2)`
struct Exp2;

impl<'a> Rule<'a> for Exp2 {
    type Root = math::Exp2Op;

    fn rewrite(&self, r: &math::Exp2Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let x = r.operand;
        let mut e = Emit::new(rw, op);
        let ty = e.ty(x);
        if unranked(&ty) {
            return false;
        }
        let ln2 = e.fconst(&ty, core::f64::consts::LN_2, Some(x));
        let mult = e.mulf(x, ln2);
        let res = e.exp(mult);
        e.done(res)
    }
}

/// `round(x)`（只 f32）：`trunc(x + copysign(0.5, x))`；指数 ≥ 23（已是整数、特殊值）原样返回
struct Round;

impl<'a> Rule<'a> for Round {
    type Root = math::RoundOp;

    fn rewrite(&self, r: &math::RoundOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let x = r.operand;
        let mut e = Emit::new(rw, op);
        let ty = e.ty(x);
        if unranked(&ty) || ty.elem_float_kind() != Some(FloatKind::F32) {
            return false;
        }
        let i32t = ty.with_element(Ty::I32);
        let half = e.fconst(&ty, 0.5, Some(x));
        let c23 = e.iconst(&i32t, 23, Some(x));
        let c127 = e.iconst(&i32t, 127, Some(x));
        let exp_mask = e.iconst(&i32t, (1 << 8) - 1, Some(x));
        let incr = e.copysign(half, x);
        let add = e.addf(x, incr);
        let fixed = e.truncated(add);
        let bits = e.bitcast(x, i32t);
        let shifted = e.shrui(bits, c23);
        let exp = e.andi(shifted, exp_mask);
        let biased = e.subi(exp, c127);
        let special = e.cmpi(CmpIPredicate::sge, biased, c23);
        let res = e.select(special, x, fixed);
        e.done(res)
    }
}

/// `ctlz(x)`：按位宽二分（`x ≤ mask` 时左移并计数），`x == 0` 时给位宽
struct Ctlz;

impl<'a> Rule<'a> for Ctlz {
    type Root = math::CountLeadingZerosOp;

    fn rewrite(&self, r: &math::CountLeadingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let operand = r.operand;
        let mut e = Emit::new(rw, op);
        let ty = e.ty(operand);
        if unranked(&ty) {
            return false;
        }
        let TypeData::Integer { width, .. } = *ty.element_type() else { return false };
        if width > 64 {
            return false;
        }
        let allbits = if width < 64 { u64::MAX >> (64 - width) } else { u64::MAX };
        let mut x = operand;
        let mut count = e.iconst(&ty, 0, Some(operand));
        let mut bw = width;
        while bw > 1 {
            let half = bw / 2;
            let bits = e.iconst(&ty, i64::from(half), Some(operand));
            let mask = e.iconst(&ty, (allbits >> half) as i64, Some(operand));
            let pred = e.cmpi(CmpIPredicate::ule, x, mask);
            let add = e.addi(count, bits);
            let shift = e.shli(x, bits);
            x = e.select(pred, shift, x);
            count = e.select(pred, add, count);
            bw /= 2;
        }
        let zero = e.iconst(&ty, 0, Some(operand));
        let pred = e.cmpi(CmpIPredicate::eq, operand, zero);
        let bwval = e.iconst(&ty, i64::from(width), Some(operand));
        let sel = e.select(pred, bwval, count);
        e.done(sel)
    }
}

/// `roundeven(x)`：先 `round`，在恰好一半、且 `round` 得到奇数时往回挪一（`round - sign`）
struct RoundEven;

impl<'a> Rule<'a> for RoundEven {
    type Root = math::RoundEvenOp;

    fn rewrite(&self, r: &math::RoundEvenOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let x = r.operand;
        let mut e = Emit::new(rw, op);
        let ty = e.ty(x);
        if unranked(&ty) {
            return false;
        }
        let Some((width, mant, _, _)) = ty.elem_float_kind().and_then(float_layout) else { return false };
        if mant == 0 {
            return false;
        }
        let ity = ty.with_element(Type::int(width));
        let exp_width = width - mant - 1;
        let c1f = e.fconst(&ty, 1.0, Some(x));
        let c0 = e.iconst(&ity, 0, Some(x));
        let c1 = e.iconst(&ity, 1, Some(x));
        let cneg1 = e.iconst(&ity, -1, Some(x));
        let c23 = e.iconst(&ity, i64::from(mant), Some(x));
        let c31 = e.iconst(&ity, i64::from(width - 1), Some(x));
        let c127 = e.iconst(&ity, ((1u64 << (exp_width - 1)) - 1) as i64, Some(x));
        let c2to22 = e.iconst(&ity, (1u64 << (mant - 1)) as i64, Some(x));
        let c23_mask = e.iconst(&ity, ((1u64 << mant) - 1) as i64, Some(x));
        let exp_mask = e.iconst(&ity, ((1u64 << exp_width) - 1) as i64, Some(x));

        let bits = e.bitcast(x, ity.clone());
        let round = e.v(&math::RoundOp { operand: x, result: e.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() });
        let round_bits = e.bitcast(round, ity);

        let s = e.shrui(bits, c23);
        let operand_exp = e.andi(s, exp_mask);
        let operand_biased = e.subi(operand_exp, c127);
        let s = e.shrui(round_bits, c23);
        let round_exp = e.andi(s, exp_mask);
        let round_biased = e.subi(round_exp, c127);

        // 移位量夹到 [0, 位宽 - 1]
        let safe_shift_right = |e: &mut Emit<'_, '_, '_>, v: ValueId, shift: ValueId| {
            let clamped = e.maxsi(shift, c0);
            let clamped = e.minsi(clamped, c31);
            e.shrui(v, clamped)
        };
        let mask_mantissa = |e: &mut Emit<'_, '_, '_>, m: ValueId, shift: ValueId| {
            let mask = safe_shift_right(e, c23_mask, shift);
            e.andi(m, mask)
        };

        let round_biased_eq0 = e.cmpi(CmpIPredicate::eq, round_biased, c0);
        let round_biased_minus1 = e.subi(round_biased, c1);
        let round_masked = mask_mantissa(&mut e, round_bits, round_biased_minus1);
        let not_even = e.cmpi(CmpIPredicate::ne, round_masked, c0);
        let not_even = e.ori(not_even, round_biased_eq0);

        let operand_eq_neg1 = e.cmpi(CmpIPredicate::eq, operand_biased, cneg1);
        let shifted = safe_shift_right(&mut e, c2to22, operand_biased);
        let expected = e.select(operand_eq_neg1, c0, shifted);
        let operand_masked = mask_mantissa(&mut e, bits, operand_biased);
        let halfway = e.cmpi(CmpIPredicate::eq, operand_masked, expected);
        let ge_neg1 = e.cmpi(CmpIPredicate::sge, operand_biased, cneg1);
        let lt23 = e.cmpi(CmpIPredicate::slt, operand_biased, c23);
        let halfway = e.andi(halfway, lt23);
        let halfway = e.andi(halfway, ge_neg1);

        let sign = e.copysign(c1f, x);
        let shifted_round = e.subf(round, sign);
        let needs_shift = e.andi(not_even, halfway);
        let res = e.select(needs_shift, shifted_round, round);
        let res = e.copysign(res, x);
        e.done(res)
    }
}

/// `rsqrt(x) = 1 / sqrt(x)`
struct Rsqrt;

impl<'a> Rule<'a> for Rsqrt {
    type Root = math::RsqrtOp;

    fn rewrite(&self, r: &math::RsqrtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let x = r.operand;
        let mut e = Emit::new(rw, op);
        let ty = e.ty(x);
        if unranked(&ty) || ty.elem_float_kind().is_none() {
            return false;
        }
        let one = e.fconst(&ty, 1.0, Some(x));
        let sqrt = e.sqrt(x);
        let res = e.divf(one, sqrt);
        e.done(res)
    }
}

/// `clampf(x, lo, hi) = maximumf(minimumf(x, hi), lo)`（带上原 op 的 fastmath）
struct ClampF;

impl<'a> Rule<'a> for ClampF {
    type Root = math::ClampFOp;

    fn rewrite(&self, r: &math::ClampFOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, op);
        let result = e.rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let min = e.v(&arith::MinimumF { lhs: r.operand, rhs: r.max, fastmath: r.fastmath.clone(), result: e.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() });
        let max = e.v(&arith::MaximumF { lhs: min, rhs: r.min, fastmath: r.fastmath.clone(), result: e.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() });
        e.done(max)
    }
}
