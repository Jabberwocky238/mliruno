//! vector 的类型约束（上游 `CommonTypeConstraints.td`）。

use alloc::{format, string::String};
use core::marker::PhantomData;

use mlircontext::{Dim, Interners, ShapedKind, Ty};

use super::type_constraint::{AnyType, TypeConstraint};
use super::shaped::container;
use crate::shaped::Shaped;

/// 定长向量：没有可伸缩的维
fn fixed(s: &Shaped<'_>) -> bool {
    s.shape.is_some_and(|d| !d.iter().any(|x| matches!(x, Dim::Scalable(_))))
}

/// 元素个数（各维之积，可伸缩维取其基数）
fn elements(s: &Shaped<'_>) -> Option<i64> {
    s.shape?.iter().try_fold(1i64, |n, d| match d {
        Dim::Static(x) | Dim::Scalable(x) => n.checked_mul(*x),
        Dim::Dynamic => None,
    })
}

/// `VectorOfNonZeroRankOf<[T]>`：秩大于 0 的 vector
pub struct VectorOfNonZeroRankOf<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for VectorOfNonZeroRankOf<T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::Vector, |s| s.rank().is_some_and(|r| r > 0))
    }

    fn summary() -> String {
        format!("vector of {} values", T::summary())
    }
}

/// `VectorOfAnyRankOf<[T]>`：任意秩（含 0 维）的 vector
pub struct VectorOfAnyRankOf<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for VectorOfAnyRankOf<T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::Vector, |_| true)
    }

    fn summary() -> String {
        format!("vector of {} values", T::summary())
    }
}

/// `FixedVectorOfAnyRank<[T]>`：定长（没有可伸缩维）的 vector
pub struct FixedVectorOfAnyRank<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for FixedVectorOfAnyRank<T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::Vector, fixed)
    }

    fn summary() -> String {
        format!("fixed-length vector of {} values", T::summary())
    }
}

/// 元素个数是 `ns` 中非 0 的某一个
fn length_in(s: &Shaped<'_>, ns: &[i64]) -> bool {
    elements(s).is_some_and(|e| ns.iter().any(|n| *n != 0 && *n == e))
}

/// 长度写成 `4/8/16`（0 表示没有）
fn lengths(ns: &[i64]) -> String {
    ns.iter().filter(|n| **n != 0).map(|n| format!("{n}")).collect::<alloc::vec::Vec<_>>().join("/")
}

/// `VectorOfLengthAndType<[N, N2, ..], [T]>`：秩大于 0、元素个数为所列之一的 vector（写成 `VectorOfLengthAndType<N, T, N2, N3, N4>`，没有的为 0）
pub struct VectorOfLengthAndType<const N: i64, T, const N2: i64 = 0, const N3: i64 = 0, const N4: i64 = 0>(PhantomData<T>);

impl<const N: i64, T: TypeConstraint, const N2: i64, const N3: i64, const N4: i64> TypeConstraint for VectorOfLengthAndType<N, T, N2, N3, N4> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::Vector, |s| s.rank().is_some_and(|r| r > 0) && length_in(s, &[N, N2, N3, N4]))
    }

    fn summary() -> String {
        format!("vector of {} values of length {}", T::summary(), lengths(&[N, N2, N3, N4]))
    }
}

/// `FixedVectorOfLengthAndType<[N, N2, ..], [T]>`：定长、元素个数为所列之一的 vector（写法同上）
pub struct FixedVectorOfLengthAndType<const N: i64, T, const N2: i64 = 0, const N3: i64 = 0, const N4: i64 = 0>(PhantomData<T>);

impl<const N: i64, T: TypeConstraint, const N2: i64, const N3: i64, const N4: i64> TypeConstraint for FixedVectorOfLengthAndType<N, T, N2, N3, N4> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::Vector, |s| fixed(s) && length_in(s, &[N, N2, N3, N4]))
    }

    fn summary() -> String {
        format!("fixed-length vector of {} values of length {}", T::summary(), lengths(&[N, N2, N3, N4]))
    }
}

/// 至少有一维可伸缩
fn scalable_any(s: &Shaped<'_>) -> bool {
    s.shape.is_some_and(|d| d.iter().any(|x| matches!(x, Dim::Scalable(_))))
}

/// `ScalableVectorOfAnyRank<[T]>`：至少一维可伸缩的 vector
pub struct ScalableVectorOfAnyRank<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for ScalableVectorOfAnyRank<T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::Vector, scalable_any)
    }

    fn summary() -> String {
        format!("scalable vector of {} values", T::summary())
    }
}

/// `ScalableVectorOfLengthAndType<[N, N2, ..], [T]>`：至少一维可伸缩、元素个数（可伸缩维取基数）为所列之一的 vector（写法同 `VectorOfLengthAndType`）
pub struct ScalableVectorOfLengthAndType<const N: i64, T, const N2: i64 = 0, const N3: i64 = 0, const N4: i64 = 0>(PhantomData<T>);

impl<const N: i64, T: TypeConstraint, const N2: i64, const N3: i64, const N4: i64> TypeConstraint for ScalableVectorOfLengthAndType<N, T, N2, N3, N4> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::Vector, |s| scalable_any(s) && length_in(s, &[N, N2, N3, N4]))
    }

    fn summary() -> String {
        format!("scalable vector of {} values of length {}", T::summary(), lengths(&[N, N2, N3, N4]))
    }
}

/// `VectorOfRankAndType<[R], [T]>`：秩为 `R`（大于 0）的 vector
pub struct VectorOfRankAndType<const R: usize, T>(PhantomData<T>);

impl<const R: usize, T: TypeConstraint> TypeConstraint for VectorOfRankAndType<R, T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::Vector, |s| R > 0 && s.rank() == Some(R))
    }

    fn summary() -> String {
        format!("vector of {} values of ranks {R}", T::summary())
    }
}

/// `AnyVectorOfNonZeroRank`
pub type AnyVectorOfNonZeroRank = VectorOfNonZeroRankOf<AnyType>;
/// `AnyVectorOfAnyRank`
pub type AnyVectorOfAnyRank = VectorOfAnyRankOf<AnyType>;
