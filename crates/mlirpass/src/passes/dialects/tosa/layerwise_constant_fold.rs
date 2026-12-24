//! `TosaLayerwiseConstantFold`：常量输入的 `tosa.transpose` / `reciprocal` / `reduce_*` 算成 `tosa.const`
//! （MLIR 的 `-tosa-layerwise-constant-fold`，`Dialect/Tosa/Transforms/TosaFolders.cpp`），连同 tosa 的规范化规则与折叠，贪心驱动。
//!
//! 只在不增加内存时折：输入常量只有这一个用户（splat 不限）；选项 `aggressive-reduce-constant` 让规约不看用户数。

use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{ApFloat, ApInt, Attribute, Const, OpId, Scalar, Ty, Type, ValueId};
use mlirformat::dialects::tosa;
use mlirformat::SsaCfg;

use crate::passes::Canonicalize;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

pub struct TosaLayerwiseConstantFold {
    driver: Canonicalize,
}

impl Default for TosaLayerwiseConstantFold {
    fn default() -> Self {
        Self::new(false)
    }
}

impl TosaLayerwiseConstantFold {
    /// `aggressive` 即 `aggressive-reduce-constant`
    pub fn new(aggressive: bool) -> Self {
        let mut rules = RuleTable::new();
        rules.add(FoldReciprocal).add(FoldTranspose);
        rules
            .add(Reduce::<tosa::ReduceAllOp>::new(aggressive))
            .add(Reduce::<tosa::ReduceAnyOp>::new(aggressive))
            .add(Reduce::<tosa::ReduceMaxOp>::new(aggressive))
            .add(Reduce::<tosa::ReduceMinOp>::new(aggressive))
            .add(Reduce::<tosa::ReduceProductOp>::new(aggressive))
            .add(Reduce::<tosa::ReduceSumOp>::new(aggressive));
        rules.tosa_canonicalization();
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl Pass for TosaLayerwiseConstantFold {
    fn name(&self) -> &str {
        "tosa-layerwise-constant-fold"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

/// `v` 由 `tosa.const` 给出时的元素常量
fn tosa_const<'a>(rw: &Rewriter<'_, 'a>, v: ValueId) -> Option<Const<'static>> {
    let c = rw.ssa().value(v).defining_op().and_then(|d| rw.ssa().op(d).get::<tosa::ConstOp>())?;
    // 同上游只折 DenseElementsAttr：sparse 不折
    if matches!(&c.values, mlircontext::Attribute::Builtin { name, .. } if name == "sparse") {
        return None;
    }
    Const::elements_attr(&c.values)
}

/// 元素常量；值全相同时记成 splat（同 `DenseElementsAttr::get`）
fn dense(ty: &Type<'static>, values: Vec<Scalar>) -> Const<'static> {
    if values.len() > 1 && values.iter().all(|v| *v == values[0]) {
        return Const::splat(values[0], ty.clone());
    }
    Const { ty: ty.clone(), values, elements: true }
}

/// 新建 `tosa.const` 替换 `op`
fn replace_with_const(rw: &mut Rewriter<'_, '_>, op: OpId, value: Const<'static>, ty: Type<'static>) -> bool {
    rw.replace_with(op, &tosa::ConstOp { values: Attribute::from(value), output: rw.ssa().interners().legacy_ty(&ty), ..Default::default() })
}

fn one_use(rw: &Rewriter<'_, '_>, v: ValueId) -> bool {
    rw.ssa().value(v).uses().len() == 1
}

/// 常量 `tosa.reciprocal`：逐元素 1 / x（浮点）
struct FoldReciprocal;

impl<'a> Rule<'a> for FoldReciprocal {
    type Root = tosa::ReciprocalOp;

    fn rewrite(&self, r: &tosa::ReciprocalOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Type::Float(kind) = *rw.ssa().value(r.input1).ty().element_type() else { return false };
        let Some(input) = tosa_const(rw, r.input1) else { return false };
        if !input.is_splat() && !one_use(rw, r.input1) {
            return false;
        }
        if rw.ssa().value(r.input1).ty_id() != r.output {
            return false;
        }
        let Some(one) = ApFloat::from_f64(kind, 1.0) else { return false };
        let Some(value) = input.map(rw.ssa().interners().legacy_type(r.output).clone(), |s| Some(Scalar::Float(one.div(s.float()?)))) else { return false };
        replace_with_const(rw, op, value, rw.ssa().interners().legacy_type(r.output).clone())
    }
}

/// 常量 `tosa.transpose`：按置换重排元素（输入常量只有这一个用户）
struct FoldTranspose;

impl<'a> Rule<'a> for FoldTranspose {
    type Root = tosa::TransposeOp;

    fn rewrite(&self, t: &tosa::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(out_shape) = rw.ssa().interners().legacy_type(t.output).static_shape() else { return false };
        if !matches!(rw.ssa().interners().legacy_type(t.output).element_type(), Type::Integer { .. } | Type::Index | Type::Float(_)) {
            return false;
        }
        let Some(attr) = rw.behaviors().fold().constant_attr(rw.ctx(), rw.ssa(), t.input1) else { return false };
        let Some(input) = Const::elements_attr(&attr) else { return false };
        if !one_use(rw, t.input1) {
            return false;
        }
        let Some(perms) = t.perms.ints() else { return false };
        let in_shape = rw.ssa().value(t.input1).ty().dims().unwrap_or_default();
        let n: i64 = in_shape.iter().product();
        if input.is_splat() || n == 0 {
            let values = if n == 0 { Vec::new() } else { vec![input.at(0)] };
            return replace_with_const(rw, op, dense(rw.ssa().interners().legacy_type(t.output), values), rw.ssa().interners().legacy_type(t.output).clone());
        }
        // 输出的步长；输入第 d 维对应输出的第 inv[d] 维
        let rank = out_shape.len();
        let mut strides = vec![1i64; rank];
        for d in (0..rank.saturating_sub(1)).rev() {
            strides[d] = strides[d + 1] * out_shape[d + 1];
        }
        let mut inv = vec![0usize; rank];
        for (i, &p) in perms.iter().enumerate() {
            let Some(slot) = usize::try_from(p).ok().and_then(|p| inv.get_mut(p)) else { return false };
            *slot = i;
        }
        let mut out = vec![input.at(0); n as usize];
        for src in 0..n {
            let (mut rest, mut dst) = (src, 0i64);
            for d in (0..in_shape.len()).rev() {
                dst += strides[inv[d]] * (rest % in_shape[d]);
                rest /= in_shape[d];
            }
            out[dst as usize] = input.at(src as usize);
        }
        let ty = rw.ssa().interners().legacy_type(t.output).clone();
        replace_with_const(rw, op, dense(&ty, out), ty)
    }
}

/// 规约 op：输入、轴、两元素合一
trait Reduction {
    fn parts(&self) -> (ValueId, &Attribute<'static>, Ty);
    fn combine(a: ApInt, b: ApInt) -> ApInt;
}

impl Reduction for tosa::ReduceAllOp {
    fn parts(&self) -> (ValueId, &Attribute<'static>, Ty) {
        (self.input, &self.axis, self.output)
    }
    fn combine(a: ApInt, b: ApInt) -> ApInt {
        a.and(b)
    }
}

impl Reduction for tosa::ReduceAnyOp {
    fn parts(&self) -> (ValueId, &Attribute<'static>, Ty) {
        (self.input, &self.axis, self.output)
    }
    fn combine(a: ApInt, b: ApInt) -> ApInt {
        a.or(b)
    }
}

impl Reduction for tosa::ReduceMaxOp {
    fn parts(&self) -> (ValueId, &Attribute<'static>, Ty) {
        (self.input, &self.axis, self.output)
    }
    fn combine(a: ApInt, b: ApInt) -> ApInt {
        if a.scmp(b).is_ge() { a } else { b }
    }
}

impl Reduction for tosa::ReduceMinOp {
    fn parts(&self) -> (ValueId, &Attribute<'static>, Ty) {
        (self.input, &self.axis, self.output)
    }
    fn combine(a: ApInt, b: ApInt) -> ApInt {
        if a.scmp(b).is_le() { a } else { b }
    }
}

impl Reduction for tosa::ReduceProductOp {
    fn parts(&self) -> (ValueId, &Attribute<'static>, Ty) {
        (self.input, &self.axis, self.output)
    }
    fn combine(a: ApInt, b: ApInt) -> ApInt {
        a.mul(b)
    }
}

impl Reduction for tosa::ReduceSumOp {
    fn parts(&self) -> (ValueId, &Attribute<'static>, Ty) {
        (self.input, &self.axis, self.output)
    }
    fn combine(a: ApInt, b: ApInt) -> ApInt {
        a.add(b)
    }
}

/// 常量输入的整数规约：沿轴逐个合一（`aggressive` 时不看输入的用户数）
struct Reduce<T> {
    aggressive: bool,
    _t: core::marker::PhantomData<fn() -> T>,
}

impl<T> Reduce<T> {
    fn new(aggressive: bool) -> Self {
        Self { aggressive, _t: core::marker::PhantomData }
    }
}

impl<'a, T: Reduction + mlircontext::Op<'a> + 'static> Rule<'a> for Reduce<T> {
    type Root = T;

    fn rewrite(&self, r: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (input, axis, output) = r.parts();
        let output = &rw.ssa().interners().legacy_type(output).clone();
        let Some(c) = rw.ssa().value(input).defining_op().and_then(|d| rw.ssa().op(d).get::<tosa::ConstOp>()) else { return false };
        if !one_use(rw, input) && !self.aggressive {
            return false;
        }
        let Some(new_shape) = output.static_shape() else { return false };
        let Some(values) = Const::elements_attr(&c.values) else { return false };
        if !matches!(values.ty.element_type(), Type::Integer { .. }) {
            return false;
        }
        let Some(old_shape) = values.ty.static_shape() else { return false };
        let Some(axis) = axis.as_i64() else { return false };
        let Ok(axis) = usize::try_from(axis) else { return false };
        if axis >= old_shape.len() {
            return false;
        }
        let stride: i64 = old_shape[axis + 1..].iter().product();
        let mut reduce_shape = old_shape.clone();
        reduce_shape[axis] = 1;
        let count: i64 = new_shape.iter().product();
        let mut out = Vec::with_capacity(count as usize);
        for index in 0..count {
            // 位置：在 reduce_shape 里展开，再按 old_shape 线性化
            let mut rest = index;
            let mut pos = vec![0i64; reduce_shape.len()];
            for d in (0..reduce_shape.len()).rev() {
                pos[d] = rest % reduce_shape[d];
                rest /= reduce_shape[d];
            }
            let mut base = 0i64;
            let mut mult = 1i64;
            for d in (0..pos.len()).rev() {
                base += pos[d] * mult;
                mult *= old_shape[d];
            }
            let Some(mut acc) = values.at(base as usize).int() else { return false };
            for k in 1..old_shape[axis] {
                let Some(x) = values.at((base + stride * k) as usize).int() else { return false };
                acc = T::combine(acc, x);
            }
            out.push(Scalar::Int(acc));
        }
        let ty = output.clone();
        replace_with_const(rw, op, dense(&ty, out), ty)
    }
}
