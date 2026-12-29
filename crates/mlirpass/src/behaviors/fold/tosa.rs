//! tosa 方言的折叠与常量物化（MLIR `Dialect/Tosa/IR/TosaCanonicalizations.cpp` 的 `fold`、`TosaOps.cpp`）。
//!
//! - 常量：`tosa.const` / `tosa.const_shape` 的值是它的属性；
//! - 逐元素：`add` / `sub` / `mul` / `intdiv` / 比较在两边都是 splat 常量时算出来，加 0、乘 1 / 0 等恒等式；
//! - 形状：`reshape` / `pad` / `slice` / `tile` / `transpose` / `reverse` / `resize` 等不改变数据时取输入，常量按结果形状重排；
//! - shape 运算（`add_shape` 等，`tosa.const_shape` 输入）逐元素算出；
//! - 物化：`!tosa.shape` 类型的整数元素常量用 `tosa.const_shape`，其余元素常量用 `tosa.const`（`TosaDialect::materializeConstant`）。

use alloc::vec;
use alloc::vec::Vec;

use core::cmp::Ordering;

use mlircontext::{Attr, AttrData, Dim, OpId, Signedness, Ty, TypeData, ValueId};
use mlirformat::{ApFloat, ApInt, Const, Scalar};
use StaticSingleAssignment;
use mlirformat::dialects::tosa;

use super::{Fold, FoldTable, Folded, Materialize};

impl FoldTable {
    /// tosa 方言的折叠与常量物化
    pub(super) fn tosa(&mut self) -> &mut Self {
        self.add::<tosa::ConstOp>().add::<tosa::ConstShapeOp>().add::<tosa::ArgmaxOp>().add::<tosa::TransposeOp>();
        self.add::<tosa::AddOp>().add::<tosa::SubOp>().add::<tosa::MulOp>().add::<tosa::IntdivOp>();
        self.add::<tosa::GreaterOp>().add::<tosa::GreaterEqualOp>().add::<tosa::EqualOp>().add::<tosa::CastOp>();
        self.add::<tosa::ReduceAllOp>().add::<tosa::ReduceAnyOp>().add::<tosa::ReduceMaxOp>();
        self.add::<tosa::ReduceMinOp>().add::<tosa::ReduceProductOp>().add::<tosa::ReduceSumOp>();
        self.add::<tosa::ReshapeOp>().add::<tosa::PadOp>().add::<tosa::ResizeOp>().add::<tosa::ReverseOp>().add::<tosa::SliceOp>();
        self.add::<tosa::SelectOp>().add::<tosa::TileOp>().add::<tosa::NegateOp>().add::<tosa::AbsOp>().add::<tosa::ReciprocalOp>();
        self.add::<tosa::DimOp>().add::<tosa::ConcatShapeOp>().add::<tosa::SliceShapeOp>();
        self.add::<tosa::AddShapeOp>().add::<tosa::SubShapeOp>().add::<tosa::MulShapeOp>().add::<tosa::DivCeilShapeOp>();
        self.add::<tosa::DivFloorShapeOp>().add::<tosa::ModShapeOp>().add::<tosa::MaxShapeOp>().add::<tosa::MinShapeOp>();
        self.add::<tosa::Exp2ShapeOp>().add::<tosa::Log2CeilShapeOp>().add::<tosa::Log2FloorShapeOp>();
        self.materialize_with::<tosa::ConstShapeOp>("tosa");
        self.materialize_with::<tosa::ConstOp>("tosa");
        self
    }
}

// ---------------------------------------------------------------- 辅助

const DYNAMIC: i64 = Dim::DYNAMIC;

/// `!tosa.shape<N>` 类型
fn is_shape_type(ty: Ty) -> bool {
    matches!(ty, TypeData::Extended(e) if &*e.name == "tosa.shape")
}

/// 有秩类型的各维
fn ranked(ty: Ty) -> Option<Vec<i64>> {
    ty.dims()
}

/// 静态形状的各维
fn static_dims(ty: Ty) -> Option<Vec<i64>> {
    let d = ty.dims()?;
    (!d.contains(&DYNAMIC)).then_some(d)
}

/// 第 `i` 个操作数的元素常量
fn elems<'c>(c: &[Option<Attr>], i: usize) -> Option<Const<'c>> {
    Const::elements_attr(c.get(i).copied().flatten()?)
}

/// 第 `i` 个操作数是 splat 元素常量时的值
fn splat_at(c: &[Option<Attr>], i: usize) -> Option<Scalar> {
    let k = elems(c, i)?;
    k.is_splat().then(|| k.at(0))
}

fn attr(k: Const<'_>) -> Folded {
    Folded::Attr(Attribute::from(k).into_static())
}

/// `ty` 形状的 splat 常量
fn splat(ty: Ty, v: Scalar) -> Folded {
    attr(Const::splat(v, ty.clone()))
}

fn value(v: ValueId) -> Option<Vec<Folded>> {
    Some(vec![Folded::Value(v)])
}

/// 类型相同就取输入（`foldToInputIfTypeMatches`）
fn to_input_if_same(ssa: &StaticSingleAssignment<'_>, input: ValueId, ty: Ty) -> Option<Vec<Folded>> {
    (ssa.value(input).ty() == ty).then(|| vec![Folded::Value(input)])
}

fn is_unsigned(ty: Ty) -> bool {
    matches!(ty.element_type(), TypeData::Integer { signedness: Signedness::Unsigned, .. })
}

fn is_int_index_float(ty: Ty) -> bool {
    matches!(ty.element_type(), TypeData::Integer { .. } | Ty::INDEX | TypeData::Float(_))
}

/// 静态可知能广播（`OpTrait::util::staticallyKnownBroadcastable`）
fn broadcastable(shapes: &[&[i64]]) -> bool {
    let rank = shapes.iter().map(|s| s.len()).max().unwrap_or(0);
    for i in 0..rank {
        let mut seen_dynamic = false;
        let mut non_one: Option<i64> = None;
        for s in shapes {
            let d = if i >= s.len() { 1 } else { s[s.len() - i - 1] };
            if d == 1 {
                continue;
            }
            if d == DYNAMIC {
                if seen_dynamic || non_one.is_some() {
                    return false;
                }
                seen_dynamic = true;
            }
            if non_one.is_some_and(|n| n != d) {
                return false;
            }
            non_one = Some(d);
        }
    }
    true
}

fn is_zero(s: Scalar) -> bool {
    match s {
        Scalar::Int(i) => i.is_zero(),
        Scalar::Float(f) => f.is_zero(),
        _ => false,
    }
}

/// 两元素合一：整数 `(l, r, 无符号)`、浮点 `(l, r)`
trait Binary {
    fn int(l: ApInt, r: ApInt, unsigned: bool) -> Option<ApInt>;
    fn float(l: ApFloat, r: ApFloat) -> Option<Scalar>;
}

struct AddF;
impl Binary for AddF {
    fn int(l: ApInt, r: ApInt, unsigned: bool) -> Option<ApInt> {
        let (v, ov) = if unsigned { l.uadd_ov(r) } else { l.sadd_ov(r) };
        (!ov).then_some(v)
    }
    fn float(l: ApFloat, r: ApFloat) -> Option<Scalar> {
        Some(Scalar::Float(l.add(r)))
    }
}

struct SubF;
impl Binary for SubF {
    fn int(l: ApInt, r: ApInt, unsigned: bool) -> Option<ApInt> {
        let (v, ov) = if unsigned { l.usub_ov(r) } else { l.ssub_ov(r) };
        (!ov).then_some(v)
    }
    fn float(l: ApFloat, r: ApFloat) -> Option<Scalar> {
        Some(Scalar::Float(l.sub(r)))
    }
}

struct MulF;
impl Binary for MulF {
    fn int(l: ApInt, r: ApInt, unsigned: bool) -> Option<ApInt> {
        if l.width != r.width {
            return None;
        }
        if l.is_zero() || r.is_zero() {
            return Some(ApInt::zero(l.width));
        }
        let (v, ov) = if unsigned { l.umul_ov(r) } else { l.smul_ov(r) };
        (!ov).then_some(v)
    }
    fn float(l: ApFloat, r: ApFloat) -> Option<Scalar> {
        Some(Scalar::Float(l.mul(r)))
    }
}

/// 向零（`CEIL` 为假）或向上取整的除法
struct DivF<const CEIL: bool>;
impl<const CEIL: bool> Binary for DivF<CEIL> {
    fn int(l: ApInt, r: ApInt, unsigned: bool) -> Option<ApInt> {
        if l.width != r.width || r.is_zero() {
            return None;
        }
        let one = ApInt::new(l.width, 1);
        if unsigned {
            let q = l.udiv(r)?;
            return Some(if CEIL && !l.urem(r)?.is_zero() { q.add(one) } else { q });
        }
        let (q, ov) = l.sdiv_ov(r)?;
        if ov {
            return None;
        }
        let rem = l.srem(r)?;
        Some(if CEIL && !rem.is_zero() && l.is_negative() == r.is_negative() { q.add(one) } else { q })
    }
    fn float(l: ApFloat, r: ApFloat) -> Option<Scalar> {
        Some(Scalar::Float(l.div(r)))
    }
}

struct ModF;
impl Binary for ModF {
    fn int(l: ApInt, r: ApInt, unsigned: bool) -> Option<ApInt> {
        if l.width != r.width || l.is_negative() || r.is_negative() || r.is_zero() {
            return None;
        }
        if unsigned { l.urem(r) } else { l.srem(r) }
    }
    fn float(_: ApFloat, _: ApFloat) -> Option<Scalar> {
        None
    }
}

struct MaxF;
impl Binary for MaxF {
    fn int(l: ApInt, r: ApInt, _: bool) -> Option<ApInt> {
        (l.width == r.width).then(|| if l.signed() >= r.signed() { l } else { r })
    }
    fn float(l: ApFloat, r: ApFloat) -> Option<Scalar> {
        Some(Scalar::Float(if l.compare(r).is_some_and(|o| o.is_ge()) { l } else { r }))
    }
}

struct MinF;
impl Binary for MinF {
    fn int(l: ApInt, r: ApInt, _: bool) -> Option<ApInt> {
        (l.width == r.width).then(|| if l.signed() <= r.signed() { l } else { r })
    }
    fn float(l: ApFloat, r: ApFloat) -> Option<Scalar> {
        Some(Scalar::Float(if l.compare(r).is_some_and(|o| o.is_le()) { l } else { r }))
    }
}

/// 比较（`>`、`>=`、`==`）：结果是 `i1`
struct CmpF<const GE: bool, const EQ: bool>;
impl<const GE: bool, const EQ: bool> Binary for CmpF<GE, EQ> {
    fn int(l: ApInt, r: ApInt, unsigned: bool) -> Option<ApInt> {
        let o = if unsigned { l.ucmp(r) } else { l.scmp(r) };
        let b = if EQ { o == Ordering::Equal } else if GE { o != Ordering::Less } else { o == Ordering::Greater };
        Some(ApInt::new(1, i128::from(b)))
    }
    fn float(l: ApFloat, r: ApFloat) -> Option<Scalar> {
        let o = l.compare(r);
        let b = if EQ { o == Some(Ordering::Equal) } else if GE { matches!(o, Some(Ordering::Greater | Ordering::Equal)) } else { o == Some(Ordering::Greater) };
        Some(Scalar::Int(ApInt::new(1, i128::from(b))))
    }
}

/// 两边都是 splat 元素常量时逐元素算出（`binaryFolder`）；`dense` 时整数的非 splat 也逐个算
fn binary<B: Binary>(lhs: &Const<'_>, rhs: &Const<'_>, ret: Ty, dense: bool) -> Option<Vec<Folded>> {
    static_dims(ret)?;
    let (le, re) = (lhs.ty.element_type(), rhs.ty.element_type());
    if le != re {
        return None;
    }
    let unsigned = matches!(le, TypeData::Integer { signedness: Signedness::Unsigned, .. });
    let one = |l: Scalar, r: Scalar, unsigned: bool| -> Option<Scalar> {
        match (l, r) {
            (Scalar::Int(l), Scalar::Int(r)) => B::int(l, r, unsigned).map(Scalar::Int),
            (Scalar::Float(l), Scalar::Float(r)) => B::float(l, r),
            _ => None,
        }
    };
    if lhs.is_splat() && rhs.is_splat() {
        return Some(vec![splat(ret, one(lhs.at(0), rhs.at(0), unsigned)?)]);
    }
    if !dense || !matches!(le, TypeData::Integer { .. } | Ty::INDEX) {
        return None;
    }
    let n = lhs.ty.element_count()?;
    let values = (0..n).map(|i| one(lhs.at(i), rhs.at(i), false)).collect::<Option<Vec<_>>>()?;
    Some(vec![attr(Const { ty: ret.clone(), values, elements: true })])
}

// ---------------------------------------------------------------- 常量

impl<'a> Fold<'a> for tosa::ConstOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.values.clone())])
    }
}

impl<'a> Fold<'a> for tosa::ConstShapeOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.values.clone())])
    }
}

// ---------------------------------------------------------------- 逐元素

impl<'a> Fold<'a> for tosa::AddOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let (lt, rt) = (ssa.value(self.input1).ty(), ssa.value(self.input2).ty());
        let (ls, rs) = (ranked(lt)?, ranked(rt)?);
        ranked(ssa.cfg().interners().legacy_type(self.output))?;
        if !is_int_index_float(lt) || !is_int_index_float(rt) {
            return None;
        }
        let bc = broadcastable(&[&ls, &rs]);
        if bc && *lt == *ssa.cfg().interners().legacy_type(self.output) && splat_at(c, 1).is_some_and(is_zero) {
            return value(self.input1);
        }
        if bc && *rt == *ssa.cfg().interners().legacy_type(self.output) && splat_at(c, 0).is_some_and(is_zero) {
            return value(self.input2);
        }
        binary::<AddF>(&elems(c, 0)?, &elems(c, 1)?, ssa.cfg().interners().legacy_type(self.output), false)
    }
}

impl<'a> Fold<'a> for tosa::SubOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let (lt, rt) = (ssa.value(self.input1).ty(), ssa.value(self.input2).ty());
        let (ls, rs) = (ranked(lt)?, ranked(rt)?);
        ranked(ssa.cfg().interners().legacy_type(self.output))?;
        if !is_int_index_float(lt) || !is_int_index_float(rt) {
            return None;
        }
        if broadcastable(&[&ls, &rs]) && *lt == *ssa.cfg().interners().legacy_type(self.output) && splat_at(c, 1).is_some_and(is_zero) {
            return value(self.input1);
        }
        binary::<SubF>(&elems(c, 0)?, &elems(c, 1)?, ssa.cfg().interners().legacy_type(self.output), false)
    }
}

/// `lhs * rhs >> shift`（舍入），结果须在 i32 内（TOSA 规范）
fn mul_shift(l: ApInt, r: ApInt, shift: u32, width: u32) -> Option<ApInt> {
    let (p, ov) = l.sext(64).smul_ov(r.sext(64));
    if ov {
        return None;
    }
    let mut v = p;
    if shift > 0 {
        v = v.add(ApInt::new(64, 1).shl(shift - 1)).ashr(shift);
        let s = v.signed();
        if s < i128::from(i32::MIN) || s > i128::from(i32::MAX) {
            return None;
        }
    }
    Some(v.trunc(width))
}

impl<'a> Fold<'a> for tosa::MulOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let (lt, rt) = (ssa.value(self.input1).ty(), ssa.value(self.input2).ty());
        let (ls, rs) = (ranked(lt)?, ranked(rt)?);
        ranked(ssa.cfg().interners().legacy_type(self.output))?;
        let elem = ssa.cfg().interners().legacy_type(self.output).element_type();
        let mut shift = 0u32;
        if matches!(elem, TypeData::Integer { width: 32, .. }) {
            let k = elems(c, 2)?;
            shift = u32::try_from(k.at(0).int()?.signed()).ok()?;
        }
        let static_out = static_dims(ssa.cfg().interners().legacy_type(self.output)).is_some();
        if let Some(z) = splat_at(c, 0).filter(|&s| is_zero(s))
            && *rt == *ssa.cfg().interners().legacy_type(self.output)
            && static_out
        {
            return Some(vec![splat(ssa.cfg().interners().legacy_type(self.output), z)]);
        }
        if let Some(z) = splat_at(c, 1).filter(|&s| is_zero(s))
            && *lt == *ssa.cfg().interners().legacy_type(self.output)
            && static_out
        {
            return Some(vec![splat(ssa.cfg().interners().legacy_type(self.output), z)]);
        }
        let is_one = |s: Option<Scalar>| match s {
            Some(Scalar::Float(f)) => f.to_f64() == 1.0,
            Some(Scalar::Int(i)) => i.signed() == 1i128 << shift,
            _ => false,
        };
        let bc = broadcastable(&[&ls, &rs]);
        if bc && *rt == *ssa.cfg().interners().legacy_type(self.output) && is_one(splat_at(c, 0)) {
            return value(self.input2);
        }
        if bc && *lt == *ssa.cfg().interners().legacy_type(self.output) && is_one(splat_at(c, 1)) {
            return value(self.input1);
        }
        let (l, r) = (splat_at(c, 0)?, splat_at(c, 1)?);
        static_dims(ssa.cfg().interners().legacy_type(self.output))?;
        let v = match (l, r) {
            (Scalar::Int(l), Scalar::Int(r)) if shift == 0 => Scalar::Int(l.mul(r)),
            (Scalar::Int(l), Scalar::Int(r)) => Scalar::Int(mul_shift(l, r, shift, elem.bit_width()?)?),
            (Scalar::Float(l), Scalar::Float(r)) => Scalar::Float(l.mul(r)),
            _ => return None,
        };
        Some(vec![splat(ssa.cfg().interners().legacy_type(self.output), v)])
    }
}

impl<'a> Fold<'a> for tosa::IntdivOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let (lt, rt) = (ssa.value(self.input1).ty(), ssa.value(self.input2).ty());
        let (ls, rs) = (ranked(lt)?, ranked(rt)?);
        ranked(ssa.cfg().interners().legacy_type(self.output))?;
        if lt.element_type() != rt.element_type() || !matches!(ssa.cfg().interners().legacy_type(self.output).element_type(), TypeData::Integer { .. }) {
            return None;
        }
        let (l, r) = (splat_at(c, 0), splat_at(c, 1));
        if let (Some(Scalar::Int(l)), Some(Scalar::Int(r))) = (l, r)
            && static_dims(ssa.cfg().interners().legacy_type(self.output)).is_some()
            && l.is_zero()
            && !r.is_zero()
        {
            return Some(vec![splat(ssa.cfg().interners().legacy_type(self.output), Scalar::Int(l))]);
        }
        if let Some(Scalar::Int(r)) = r
            && broadcastable(&[&ls, &rs])
            && *lt == *ssa.cfg().interners().legacy_type(self.output)
            && r.is_one()
        {
            return value(self.input1);
        }
        if let (Some(Scalar::Int(l)), Some(Scalar::Int(r))) = (l, r)
            && !r.is_zero()
        {
            let v = DivF::<false>::int(l, r, is_unsigned(ssa.cfg().interners().legacy_type(self.output)))?;
            static_dims(ssa.cfg().interners().legacy_type(self.output))?;
            return Some(vec![splat(ssa.cfg().interners().legacy_type(self.output), Scalar::Int(v))]);
        }
        None
    }
}

impl<'a> Fold<'a> for tosa::GreaterOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        binary::<CmpF<false, false>>(&elems(c, 0)?, &elems(c, 1)?, ssa.cfg().interners().legacy_type(self.output), false)
    }
}

impl<'a> Fold<'a> for tosa::GreaterEqualOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        binary::<CmpF<true, false>>(&elems(c, 0)?, &elems(c, 1)?, ssa.cfg().interners().legacy_type(self.output), false)
    }
}

impl<'a> Fold<'a> for tosa::EqualOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        if matches!(ssa.value(self.input1).ty().element_type(), TypeData::Integer { .. }) && static_dims(ssa.cfg().interners().legacy_type(self.output)).is_some() && self.input1 == self.input2 {
            return Some(vec![splat(ssa.cfg().interners().legacy_type(self.output), Scalar::Int(ApInt::new(1, 1)))]);
        }
        binary::<CmpF<false, true>>(&elems(c, 0)?, &elems(c, 1)?, ssa.cfg().interners().legacy_type(self.output), false)
    }
}

/// 浮点四舍六入五成双转整数，超出范围取边界
fn float_to_int(f: ApFloat, width: u32, unsigned: bool) -> ApInt {
    let r = f.to_f64().round_ties_even();
    let w = width as i32;
    let (lo, hi) = if unsigned { (0f64, 2f64.powi(w) - 1.0) } else { (-(2f64.powi(w - 1)), 2f64.powi(w - 1) - 1.0) };
    let v = if r.is_nan() { 0.0 } else { r.clamp(lo, hi) };
    ApInt::new(width, v as i128)
}

impl<'a> Fold<'a> for tosa::CastOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let in_ty = ssa.value(self.input).ty();
        if *in_ty == *ssa.cfg().interners().legacy_type(self.output) {
            return value(self.input);
        }
        static_dims(ssa.cfg().interners().legacy_type(self.output))?;
        let k = elems(c, 0)?;
        if !k.is_splat() {
            return None;
        }
        let (ie, oe) = (in_ty.element_type(), ssa.cfg().interners().legacy_type(self.output).element_type());
        let v = match (ie, oe, k.at(0)) {
            (TypeData::Float(_), TypeData::Float(kind), Scalar::Float(f)) => Scalar::Float(f.convert(*kind)?),
            (TypeData::Integer { signedness, .. }, TypeData::Float(kind), Scalar::Int(i)) => {
                let x = if *signedness == Signedness::Unsigned { i.unsigned() as f64 } else { i.signed() as f64 };
                Scalar::Float(ApFloat::from_f64(*kind, x)?)
            }
            (TypeData::Float(_), TypeData::Integer { signedness, width }, Scalar::Float(f)) => Scalar::Int(float_to_int(f, *width, *signedness == Signedness::Unsigned)),
            (TypeData::Integer { signedness, width: iw }, TypeData::Integer { width: ow, .. }, Scalar::Int(i)) => Scalar::Int(if *ow == 1 {
                ApInt::new(1, i128::from(!i.is_zero()))
            } else if iw > ow {
                i.trunc(*ow)
            } else if *signedness == Signedness::Unsigned || *iw == 1 {
                i.zext(*ow)
            } else {
                i.sext(*ow)
            }),
            _ => return None,
        };
        Some(vec![splat(ssa.cfg().interners().legacy_type(self.output), v)])
    }
}

impl<'a> Fold<'a> for tosa::ArgmaxOp {
    /// 输入、输出都是静态形状，沿 `axis` 长度为 1：全 0
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let shape = static_dims(ssa.value(self.input).ty())?;
        static_dims(ssa.cfg().interners().legacy_type(self.output))?;
        let axis = usize::try_from(self.axis.as_i64()?).ok()?;
        let TypeData::Integer { width, .. } = ssa.cfg().interners().legacy_type(self.output).element_type() else { return None };
        if *shape.get(axis)? != 1 {
            return None;
        }
        Some(vec![splat(ssa.cfg().interners().legacy_type(self.output), Scalar::Int(ApInt::new(*width, 0)))])
    }
}

// ---------------------------------------------------------------- 规约

/// 输入与结果同类型，零秩或沿轴长度为 1：取输入
fn reduce(ssa: &StaticSingleAssignment<'_>, input: ValueId, axis: Attr, output: Ty) -> Option<Vec<Folded>> {
    let ty = ssa.value(input).ty();
    let shape = ranked(ty)?;
    if ty != output {
        return None;
    }
    let axis = usize::try_from(axis.as_i64()?).ok()?;
    (shape.is_empty() || shape.get(axis) == Some(&1)).then(|| vec![Folded::Value(input)])
}

impl<'a> Fold<'a> for tosa::ReduceAllOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        reduce(ssa, self.input, &self.axis, ssa.cfg().interners().legacy_type(self.output))
    }
}

impl<'a> Fold<'a> for tosa::ReduceAnyOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        reduce(ssa, self.input, &self.axis, ssa.cfg().interners().legacy_type(self.output))
    }
}

impl<'a> Fold<'a> for tosa::ReduceMaxOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        reduce(ssa, self.input, &self.axis, ssa.cfg().interners().legacy_type(self.output))
    }
}

impl<'a> Fold<'a> for tosa::ReduceMinOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        reduce(ssa, self.input, &self.axis, ssa.cfg().interners().legacy_type(self.output))
    }
}

impl<'a> Fold<'a> for tosa::ReduceProductOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        reduce(ssa, self.input, &self.axis, ssa.cfg().interners().legacy_type(self.output))
    }
}

impl<'a> Fold<'a> for tosa::ReduceSumOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        reduce(ssa, self.input, &self.axis, ssa.cfg().interners().legacy_type(self.output))
    }
}

// ---------------------------------------------------------------- 形状类

/// `tosa.const_shape` 给出的元素常量
fn shape_const<'a>(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<Const<'static>> {
    let c = ssa.value(v).defining_op().and_then(|d| ssa.op(d).get::<tosa::ConstShapeOp>())?;
    Const::elements_attr(&c.values)
}

impl<'a> Fold<'a> for tosa::ReshapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let it = ssa.value(self.input1).ty();
        ranked(it)?;
        let out = ranked(ssa.cfg().interners().legacy_type(self.output))?;
        if *it == *ssa.cfg().interners().legacy_type(self.output) && out.iter().filter(|&&d| d == DYNAMIC).count() < 2 {
            return value(self.input1);
        }
        // reshape(reshape(x)) 由原地改写处理
        if ssa.value(self.input1).defining_op().is_some_and(|d| ssa.op(d).is::<tosa::ReshapeOp>()) {
            return None;
        }
        if !is_int_index_float(it) {
            return None;
        }
        let k = elems(c, 0)?;
        static_dims(ssa.cfg().interners().legacy_type(self.output))?;
        if k.is_splat() {
            return Some(vec![splat(ssa.cfg().interners().legacy_type(self.output), k.at(0))]);
        }
        if ssa.value(self.input1).uses().len() != 1 {
            return None;
        }
        let shape = shape_const(ssa, self.shape)?.ints()?;
        let ty = Type::tensor(&shape, k.ty.element_type().clone());
        Some(vec![attr(Const { ty, values: k.values.clone(), elements: true })])
    }

    /// `reshape(reshape(x))` → `reshape(x)`
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let inner = ssa.value(self.input1).defining_op().and_then(|d| ssa.op(d).get::<tosa::ReshapeOp>())?;
        Some(Self { input1: inner.input1, ..self.clone() })
    }
}

impl<'a> Fold<'a> for tosa::PadOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        if ssa.value(self.input1).ty() != self.output {
            return None;
        }
        let k = elems(c, 1)?;
        (k.is_splat() && is_zero(k.at(0))).then(|| vec![Folded::Value(self.input1)])
    }
}

impl<'a> Fold<'a> for tosa::ResizeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let (scale, offset, border) = (elems(c, 1)?.ints()?, elems(c, 2)?.ints()?, elems(c, 3)?.ints()?);
        if scale.len() != 4 || offset.len() != 2 || border.len() != 2 {
            return None;
        }
        if scale[0] != scale[1] || scale[2] != scale[3] || offset != [0, 0] || border != [0, 0] {
            return None;
        }
        to_input_if_same(ssa, self.input, ssa.cfg().interners().legacy_type(self.output))
    }
}

impl<'a> Fold<'a> for tosa::ReverseOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let shape = ranked(ssa.value(self.input1).ty())?;
        let axis = usize::try_from(self.axis.as_i64()?).ok()?;
        let is_splat = elems(c, 0).is_some_and(|k| k.is_splat());
        if !is_splat && shape.get(axis) != Some(&1) {
            return None;
        }
        to_input_if_same(ssa, self.input1, ssa.cfg().interners().legacy_type(self.output))
    }
}

impl<'a> Fold<'a> for tosa::SliceOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let it = ssa.value(self.input1).ty();
        let in_shape = ranked(it)?;
        ranked(ssa.cfg().interners().legacy_type(self.output))?;
        if *it == *ssa.cfg().interners().legacy_type(self.output) && static_dims(it).is_some() {
            return value(self.input1);
        }
        let start = elems(c, 1)?.ints()?;
        if start.iter().all(|&s| s == 0) {
            let size = elems(c, 2)?.ints()?;
            let full = size.iter().enumerate().all(|(i, &s)| if in_shape.get(i) == Some(&DYNAMIC) { s == -1 } else { s == -1 || Some(&s) == in_shape.get(i) });
            if full {
                return value(self.input1);
            }
        }
        let k = elems(c, 0)?;
        if !is_int_index_float(it) || !is_int_index_float(ssa.cfg().interners().legacy_type(self.output)) {
            return None;
        }
        let out = static_dims(ssa.cfg().interners().legacy_type(self.output))?;
        if k.is_splat() {
            return Some(vec![splat(ssa.cfg().interners().legacy_type(self.output), k.at(0))]);
        }
        static_dims(it)?;
        if out.iter().product::<i64>() == 1 {
            let mut index = 0i64;
            for (d, &s) in start.iter().enumerate() {
                index = index * in_shape[d] + s;
            }
            return Some(vec![splat(ssa.cfg().interners().legacy_type(self.output), k.at(usize::try_from(index).ok()?))]);
        }
        None
    }
}

impl<'a> Fold<'a> for tosa::SelectOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let (pt, tt, ft) = (ssa.value(self.input1).ty(), ssa.value(self.input2).ty(), ssa.value(self.input3).ty());
        let (ps, ts, fs) = (ranked(pt)?, ranked(tt)?, ranked(ft)?);
        if self.input2 == self.input3 && *tt == *ssa.cfg().interners().legacy_type(self.output) && broadcastable(&[&ps, &ts]) {
            return value(self.input2);
        }
        let Scalar::Int(p) = splat_at(c, 0)? else { return None };
        let bc = broadcastable(&[&ps, &ts, &fs]);
        if !p.is_zero() && *tt == *ssa.cfg().interners().legacy_type(self.output) && bc {
            return value(self.input2);
        }
        if p.is_zero() && *ft == *ssa.cfg().interners().legacy_type(self.output) && bc {
            return value(self.input3);
        }
        None
    }
}

impl<'a> Fold<'a> for tosa::TileOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        if ssa.value(self.input1).ty() != self.output {
            return None;
        }
        let m = elems(c, 1)?.ints()?;
        m.iter().all(|&x| x == 1).then(|| vec![Folded::Value(self.input1)])
    }
}

impl<'a> Fold<'a> for tosa::TransposeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        if let Some(k) = elems(c, 0)
            && k.is_splat()
            && static_dims(ssa.cfg().interners().legacy_type(self.output)).is_some()
            && k.ty.element_type() == ssa.cfg().interners().legacy_type(self.output).element_type()
        {
            return Some(vec![splat(ssa.cfg().interners().legacy_type(self.output), k.at(0))]);
        }
        let perms = self.perms.ints()?;
        if !perms.iter().enumerate().all(|(i, &p)| p == i as i64) {
            return None;
        }
        to_input_if_same(ssa, self.input1, ssa.cfg().interners().legacy_type(self.output))
    }
}

/// 零点常量为 0
fn zero_point_is_zero(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> bool {
    ssa.value(v)
        .defining_op()
        .and_then(|d| ssa.op(d).get::<tosa::ConstOp>())
        .and_then(|c| Const::elements_attr(&c.values))
        .is_some_and(|k| k.is_splat() && is_zero(k.at(0)))
}

impl<'a> Fold<'a> for tosa::NegateOp {
    /// `negate(negate(x))`，四个零点都是常量 0：取 x
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let inner = ssa.value(self.input1).defining_op().and_then(|d| ssa.op(d).get::<tosa::NegateOp>())?;
        let zps = [self.input1_zp, self.output_zp, inner.input1_zp, inner.output_zp];
        if !zps.iter().all(|&z| zero_point_is_zero(ssa, z)) {
            return None;
        }
        to_input_if_same(ssa, inner.input1, ssa.cfg().interners().legacy_type(self.output))
    }
}

impl<'a> Fold<'a> for tosa::AbsOp {
    /// `abs(abs(x))` = `abs(x)`
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        ssa.value(self.input1).defining_op().filter(|&d| ssa.op(d).is::<tosa::AbsOp>())?;
        to_input_if_same(ssa, self.input1, ssa.cfg().interners().legacy_type(self.output))
    }
}

impl<'a> Fold<'a> for tosa::ReciprocalOp {
    /// splat 浮点常量：1 / x
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let Scalar::Float(f) = splat_at(c, 0)? else { return None };
        static_dims(ssa.cfg().interners().legacy_type(self.output))?;
        let one = ApFloat::from_f64(f.kind, 1.0)?;
        Some(vec![splat(ssa.cfg().interners().legacy_type(self.output), Scalar::Float(one.div(f)))])
    }
}

impl<'a> Fold<'a> for tosa::DimOp {
    /// 静态的维：`dense<n> : tensor<1xindex>`
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let shape = ranked(ssa.value(self.input1).ty())?;
        let axis = usize::try_from(self.axis.as_i64()?).ok()?;
        let d = *shape.get(axis)?;
        if d == DYNAMIC {
            return None;
        }
        Some(vec![attr(Const::splat(Scalar::Int(ApInt::new(64, i128::from(d))), Type::tensor(&[1], Ty::INDEX)))])
    }
}

// ---------------------------------------------------------------- shape 运算

/// 两个 `const_shape` 逐元素算（`binaryFold`）
fn shape_binary<B: Binary>(ssa: &StaticSingleAssignment<'_>, a: ValueId, b: ValueId) -> Option<Vec<Folded>> {
    let (l, r) = (shape_const(ssa, a)?, shape_const(ssa, b)?);
    let ty = l.ty.clone();
    binary::<B>(&l, &r, &ty, true)
}

/// 一个 `const_shape` 逐元素算（`unaryShapeFold`）
fn shape_unary(ssa: &StaticSingleAssignment<'_>, a: ValueId, f: impl Fn(ApInt) -> Option<ApInt>) -> Option<Vec<Folded>> {
    let k = shape_const(ssa, a)?;
    let n = k.ty.element_count()?;
    let values = (0..n).map(|i| f(k.at(i).int()?).map(Scalar::Int)).collect::<Option<Vec<_>>>()?;
    let ty = k.ty.clone();
    Some(vec![attr(Const { ty, values, elements: true })])
}

impl<'a> Fold<'a> for tosa::AddShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        shape_binary::<AddF>(ssa, self.input1, self.input2)
    }
}

impl<'a> Fold<'a> for tosa::SubShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        shape_binary::<SubF>(ssa, self.input1, self.input2)
    }
}

impl<'a> Fold<'a> for tosa::MulShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        shape_binary::<MulF>(ssa, self.input1, self.input2)
    }
}

/// 形状除法：左边非负、右边为正才折
struct ShapeDivF<const CEIL: bool>;
impl<const CEIL: bool> Binary for ShapeDivF<CEIL> {
    fn int(l: ApInt, r: ApInt, unsigned: bool) -> Option<ApInt> {
        if l.is_negative() || r.is_negative() || r.is_zero() {
            return None;
        }
        DivF::<CEIL>::int(l, r, unsigned)
    }
    fn float(_: ApFloat, _: ApFloat) -> Option<Scalar> {
        None
    }
}

impl<'a> Fold<'a> for tosa::DivCeilShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        shape_binary::<ShapeDivF<true>>(ssa, self.input1, self.input2)
    }
}

impl<'a> Fold<'a> for tosa::DivFloorShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        shape_binary::<ShapeDivF<false>>(ssa, self.input1, self.input2)
    }
}

impl<'a> Fold<'a> for tosa::ModShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        shape_binary::<ModF>(ssa, self.input1, self.input2)
    }
}

impl<'a> Fold<'a> for tosa::MaxShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        shape_binary::<MaxF>(ssa, self.input1, self.input2)
    }
}

impl<'a> Fold<'a> for tosa::MinShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        shape_binary::<MinF>(ssa, self.input1, self.input2)
    }
}

impl<'a> Fold<'a> for tosa::Exp2ShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        shape_unary(ssa, self.input, |v| {
            let s = v.signed();
            (s >= 0 && s < i128::from(v.width)).then(|| ApInt::new(v.width, 1).shl(s as u32))
        })
    }
}

impl<'a> Fold<'a> for tosa::Log2CeilShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        shape_unary(ssa, self.input, |v| {
            (v.signed() > 0).then(|| {
                let floor = v.log2();
                ApInt::new(v.width, i128::from(if v.is_power_of_two() { floor } else { floor + 1 }))
            })
        })
    }
}

impl<'a> Fold<'a> for tosa::Log2FloorShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        shape_unary(ssa, self.input, |v| (v.signed() > 0).then(|| ApInt::new(v.width, i128::from(v.log2()))))
    }
}

impl<'a> Fold<'a> for tosa::ConcatShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        if self.input.is_empty() {
            return None;
        }
        let mut values = Vec::new();
        for &v in &self.input {
            let k = shape_const(ssa, v)?;
            values.extend((0..k.ty.element_count()?).map(|i| k.at(i)));
        }
        let ty = Type::tensor(&[values.len() as i64], Ty::INDEX);
        Some(vec![attr(Const { ty, values, elements: true })])
    }
}

impl<'a> Fold<'a> for tosa::SliceShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let k = shape_const(ssa, self.input)?;
        let n = k.ty.element_count()?;
        let start = elems(c, 1)?.at(0).int()?.signed();
        let size = elems(c, 2)?.at(0).int()?.signed();
        if size <= 0 || start < 0 || (start + size) as usize > n {
            return None;
        }
        let values: Vec<Scalar> = (start..start + size).map(|i| k.at(i as usize)).collect();
        let ty = Type::tensor(&[values.len() as i64], Ty::INDEX);
        Some(vec![attr(Const { ty, values, elements: true })])
    }
}

// ---------------------------------------------------------------- 物化

/// 元素常量（`dense<..>` 等）
fn is_elements(value: Attr) -> bool {
    Const::elements_attr(value).is_some() || matches!(value, AttrData::Builtin { name, .. } if &**name == "dense_resource")
}

impl<'a> Materialize<'a> for tosa::ConstShapeOp {
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, h: Ty) -> Option<Self> {
        let ty = ssa.cfg().interners().legacy_type(h);
        if !is_shape_type(ty) || !is_elements(value) {
            return None;
        }
        Some(Self { values: value.clone(), output: h, ..Default::default() })
    }
}

impl<'a> Materialize<'a> for tosa::ConstOp {
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, h: Ty) -> Option<Self> {
        let ty = ssa.cfg().interners().legacy_type(h);
        if is_shape_type(ty) || !is_elements(value) {
            return None;
        }
        Some(Self { values: value.clone(), output: h, ..Default::default() })
    }
}
