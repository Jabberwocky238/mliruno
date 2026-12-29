//! `ConfinedAttr` 的谓词（上游 `CommonAttrConstraints.td`）：整数的取值、数组的项数与次序。

use alloc::{format, string::String, vec::Vec};

use mlircontext::{Attr, AttrData, Interners};

use super::attr_constraint::AttrConstraint;
use super::attr_scalar::int_attr;
use crate::Const;

fn int_value(itn: &Interners, a: Attr) -> Option<i128> {
    int_attr(itn, a).map(|(v, _)| v)
}

/// `IntMinValue<n>`
pub struct IntMinValue<const N: i64>;

impl<const N: i64> AttrConstraint for IntMinValue<N> {
    fn holds(itn: &Interners, a: Attr) -> bool {
        int_value(itn, a).is_some_and(|v| v >= i128::from(N))
    }

    fn summary() -> String {
        format!("whose minimum value is {N}")
    }
}

/// `IntMaxValue<n>`
pub struct IntMaxValue<const N: i64>;

impl<const N: i64> AttrConstraint for IntMaxValue<N> {
    fn holds(itn: &Interners, a: Attr) -> bool {
        int_value(itn, a).is_some_and(|v| v <= i128::from(N))
    }

    fn summary() -> String {
        format!("whose maximum value is {N}")
    }
}

/// `IntNEQValue<n>`
pub struct IntNEQValue<const N: i64>;

impl<const N: i64> AttrConstraint for IntNEQValue<N> {
    fn holds(itn: &Interners, a: Attr) -> bool {
        int_value(itn, a).is_some_and(|v| v != i128::from(N))
    }

    fn summary() -> String {
        format!("whose value is not {N}")
    }
}

/// `IntNonNegative`
pub struct IntNonNegative;

impl AttrConstraint for IntNonNegative {
    fn holds(itn: &Interners, a: Attr) -> bool {
        int_value(itn, a).is_some_and(|v| v >= 0)
    }

    fn summary() -> String {
        String::from("whose value is non-negative")
    }
}

/// `IntPositive`
pub struct IntPositive;

impl AttrConstraint for IntPositive {
    fn holds(itn: &Interners, a: Attr) -> bool {
        int_value(itn, a).is_some_and(|v| v > 0)
    }

    fn summary() -> String {
        String::from("whose value is positive")
    }
}

/// `IntPowerOf2`
pub struct IntPowerOf2;

impl AttrConstraint for IntPowerOf2 {
    fn holds(itn: &Interners, a: Attr) -> bool {
        int_value(itn, a).is_some_and(|v| v > 0 && v & (v - 1) == 0)
    }

    fn summary() -> String {
        String::from("whose value is a power of two > 0")
    }
}

/// `IntPositivePowerOf2`（`AllAttrOf<[IntPositive, IntPowerOf2]>`，名字以 " and " 相连）
pub struct IntPositivePowerOf2;

impl AttrConstraint for IntPositivePowerOf2 {
    fn holds(itn: &Interners, a: Attr) -> bool {
        IntPositive::holds(itn, a) && IntPowerOf2::holds(itn, a)
    }

    fn summary() -> String {
        format!("{} and {}", IntPositive::summary(), IntPowerOf2::summary())
    }
}

/// 未用的 `IntIsOneOf` 参数位（`i64::MIN`）
const NONE: i64 = i64::MIN;

/// `IntIsOneOf<[a, b, ..]>`：写成 `IntIsOneOf<a, b, ..>`（至多 8 个）
pub struct IntIsOneOf<
    const A: i64,
    const B: i64 = { i64::MIN },
    const C: i64 = { i64::MIN },
    const D: i64 = { i64::MIN },
    const E: i64 = { i64::MIN },
    const F: i64 = { i64::MIN },
    const G: i64 = { i64::MIN },
    const H: i64 = { i64::MIN },
>;

impl<const A: i64, const B: i64, const C: i64, const D: i64, const E: i64, const F: i64, const G: i64, const H: i64> AttrConstraint for IntIsOneOf<A, B, C, D, E, F, G, H> {
    fn holds(itn: &Interners, a: Attr) -> bool {
        int_value(itn, a).is_some_and(|v| [A, B, C, D, E, F, G, H].iter().any(|x| *x != NONE && i128::from(*x) == v))
    }

    fn summary() -> String {
        let vals: Vec<String> = [A, B, C, D, E, F, G, H].iter().filter(|x| **x != NONE).map(|x| format!("{x}")).collect();
        format!("whose value is one of {{{}}}", vals.join(", "))
    }
}

/// 数组属性的项数（`Array` 或稠密数组）
fn count(itn: &Interners, a: Attr) -> Option<usize> {
    match itn.attr_data(a) {
        AttrData::Array(xs) => Some(xs.len()),
        AttrData::DenseArray { values, .. } => Some(values.len()),
        _ => None,
    }
}

/// `ArrayCount<n>` / `DenseArrayCount<n>`
pub struct ArrayCount<const N: usize>;

impl<const N: usize> AttrConstraint for ArrayCount<N> {
    fn holds(itn: &Interners, a: Attr) -> bool {
        count(itn, a) == Some(N)
    }

    fn summary() -> String {
        format!("with exactly {N} elements")
    }
}

pub type DenseArrayCount<const N: usize> = ArrayCount<N>;

/// `ArrayMinCount<n>` / `DenseArrayMinCt<n>`
pub struct ArrayMinCount<const N: usize>;

impl<const N: usize> AttrConstraint for ArrayMinCount<N> {
    fn holds(itn: &Interners, a: Attr) -> bool {
        count(itn, a).is_some_and(|c| c >= N)
    }

    fn summary() -> String {
        format!("with at least {N} elements")
    }
}

pub type DenseArrayMinCt<const N: usize> = ArrayMinCount<N>;

/// `ArrayMaxCount<n>` / `DenseArrayMaxCt<n>`
pub struct ArrayMaxCount<const N: usize>;

impl<const N: usize> AttrConstraint for ArrayMaxCount<N> {
    fn holds(itn: &Interners, a: Attr) -> bool {
        count(itn, a).is_some_and(|c| c <= N)
    }

    fn summary() -> String {
        format!("with at most {N} elements")
    }
}

pub type DenseArrayMaxCt<const N: usize> = ArrayMaxCount<N>;

/// 稠密数组的值（不是稠密数组时为 `None`）
fn dense(itn: &Interners, a: Attr) -> Option<Vec<i64>> {
    matches!(itn.attr_data(a), AttrData::DenseArray { .. }).then(|| Const::ints_of(itn, a)).flatten()
}

/// `DenseArrayStrictlyPositive<..>`（不带参数：数组种类由字段的种类约束查）
pub struct DenseArrayStrictlyPositive;

impl AttrConstraint for DenseArrayStrictlyPositive {
    fn holds(itn: &Interners, a: Attr) -> bool {
        dense(itn, a).is_some_and(|v| v.iter().all(|x| *x > 0))
    }

    fn summary() -> String {
        String::from("whose value is positive")
    }
}

/// `DenseArrayNonNegative<..>`
pub struct DenseArrayNonNegative;

impl AttrConstraint for DenseArrayNonNegative {
    fn holds(itn: &Interners, a: Attr) -> bool {
        dense(itn, a).is_some_and(|v| v.iter().all(|x| *x >= 0))
    }

    fn summary() -> String {
        String::from("whose value is non-negative")
    }
}

/// `DenseArraySorted<..>`
pub struct DenseArraySorted;

impl AttrConstraint for DenseArraySorted {
    fn holds(itn: &Interners, a: Attr) -> bool {
        dense(itn, a).is_some_and(|v| v.windows(2).all(|w| w[0] <= w[1]))
    }

    fn summary() -> String {
        String::from("should be in non-decreasing order")
    }
}

/// `DenseArrayStrictlySorted<..>`
pub struct DenseArrayStrictlySorted;

impl AttrConstraint for DenseArrayStrictlySorted {
    fn holds(itn: &Interners, a: Attr) -> bool {
        dense(itn, a).is_some_and(|v| v.windows(2).all(|w| w[0] < w[1]))
    }

    fn summary() -> String {
        String::from("should be in increasing order")
    }
}
