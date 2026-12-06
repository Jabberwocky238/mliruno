//! arith 方言的折叠与常量物化（整数标量）

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, IntoStatic, OpId, Type};
use mlirformat::SsaCfg;
use mlirformat::dialects::arith;

use super::{Fold, FoldTable, Folded, Materialize};

pub(super) fn register(t: &mut FoldTable) {
    t.add::<arith::Constant>().add::<arith::AddI>().add::<arith::SubI>().add::<arith::MulI>();
    t.materialize_with::<arith::Constant>("arith");
}

impl<'a> Fold<'a> for arith::Constant {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.value.clone())])
    }
}

impl<'a> Materialize<'a> for arith::Constant {
    fn materialize(value: &Attribute<'static>, ty: &Type<'a>) -> Option<Self> {
        Some(Self {
            value: value.clone(),
            result: ty.clone().into_static(),
            ..Default::default()
        })
    }
}

impl<'a> Fold<'a> for arith::AddI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        binary(&self.result, c, self.lhs, |a, b| Some(a.wrapping_add(b)), |b| (b == 0).then_some(Side::Lhs))
    }
}

impl<'a> Fold<'a> for arith::SubI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        if self.lhs == self.rhs {
            return Some(vec![Folded::Attr(int(0, &self.result)?)]);
        }
        binary(&self.result, c, self.lhs, |a, b| Some(a.wrapping_sub(b)), |b| (b == 0).then_some(Side::Lhs))
    }
}

impl<'a> Fold<'a> for arith::MulI {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        binary(
            &self.result,
            c,
            self.lhs,
            |a, b| Some(a.wrapping_mul(b)),
            |b| match b {
                0 => Some(Side::Zero),
                1 => Some(Side::Lhs),
                _ => None,
            },
        )
    }
}

/// 只有右操作数是常量时的化简结果
enum Side {
    /// 等于左操作数
    Lhs,
    /// 等于 0
    Zero,
}

/// 二元整数运算：两边都是常量就算出来；只有右边是常量时按 `right` 化简
fn binary(ty: &Type<'static>, c: &[Option<Attribute<'static>>], lhs: mlircontext::ValueId, both: impl Fn(i128, i128) -> Option<i128>, right: impl Fn(i128) -> Option<Side>) -> Option<Vec<Folded>> {
    let width = width(ty)?;
    let get = |i: usize| c.get(i)?.as_ref().and_then(|a| value(a, width));
    let r = match (get(0), get(1)) {
        (Some(a), Some(b)) => Folded::Attr(int(both(a, b)?, ty)?),
        (None, Some(b)) => match right(b)? {
            Side::Lhs => Folded::Value(lhs),
            Side::Zero => Folded::Attr(int(0, ty)?),
        },
        _ => return None,
    };
    Some(vec![r])
}

/// 整数标量的位宽（`index` 按 64 位）
fn width(ty: &Type<'_>) -> Option<u32> {
    match ty {
        Type::Integer { width, .. } if *width <= 64 => Some(*width),
        Type::Index => Some(64),
        _ => None,
    }
}

/// 整数常量的值，按位宽做有符号截断
fn value(a: &Attribute<'_>, width: u32) -> Option<i128> {
    let v = match a {
        Attribute::Int { lit, .. } => parse(lit.trim())?,
        Attribute::Bool(b) => i128::from(*b),
        _ => return None,
    };
    Some(wrap(v, width))
}

fn parse(s: &str) -> Option<i128> {
    match s {
        "true" => return Some(1),
        "false" => return Some(0),
        _ => {}
    }
    let (neg, s) = s.strip_prefix('-').map_or((false, s), |r| (true, r));
    let v = match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(h) => i128::from_str_radix(h, 16).ok()?,
        None => s.parse::<i128>().ok()?,
    };
    Some(if neg { -v } else { v })
}

/// 截断到 `width` 位并按有符号解释（i1 解释为 0 / 1）
fn wrap(v: i128, width: u32) -> i128 {
    if width == 1 {
        return v & 1;
    }
    let shift = 128 - width;
    (v << shift) >> shift
}

/// 值为 `v`、类型为 `ty` 的整数常量（MLIR 打印 i1 为 true / false）
fn int(v: i128, ty: &Type<'static>) -> Option<Attribute<'static>> {
    let w = width(ty)?;
    let v = wrap(v, w);
    Some(if w == 1 && matches!(ty, Type::Integer { .. }) {
        Attribute::Bool(v != 0)
    } else {
        Attribute::Int {
            lit: alloc::format!("{v}").into(),
            ty: Some(ty.clone()),
        }
    })
}
