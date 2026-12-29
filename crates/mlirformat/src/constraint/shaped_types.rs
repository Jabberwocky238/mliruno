//! 有形状容器的类型约束（上游 `CommonTypeConstraints.td`、`SparseTensorAttrDefs.td`），名字同 ODS；`T` 是元素的约束（元组为任一）。

use alloc::{format, string::String};
use core::marker::PhantomData;

use mlircontext::{Attribute, Dim, Interners, ShapedKind, Ty};

use super::types::{AnyType, TypeConstraint};
use crate::shaped::Shaped;

/// `ty` 是 `kind` 种的容器、满足 `more`，且元素满足 `T`
fn container<T: TypeConstraint>(itn: &Interners, ty: Ty, kind: ShapedKind, more: impl Fn(&Shaped<'_>) -> bool) -> bool {
    Shaped::of(ty, itn).is_some_and(|s| s.kind == kind && more(&s) && T::holds(itn, s.elem))
}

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

/// `TensorOf<[T]>`：有秩或无秩的 tensor
pub struct TensorOf<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for TensorOf<T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::Tensor, |_| true)
    }

    fn summary() -> String {
        format!("tensor of {} values", T::summary())
    }
}

/// `RankedTensorOf<[T]>`
pub struct RankedTensorOf<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for RankedTensorOf<T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::Tensor, |s| s.shape.is_some())
    }

    fn summary() -> String {
        format!("ranked tensor of {} values", T::summary())
    }
}

/// `AnyTensor`
pub type AnyTensor = TensorOf<AnyType>;

/// `TensorOrMemRef<[T]>`：tensor 或 memref（有秩无秩都算）
pub struct TensorOrMemRef<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for TensorOrMemRef<T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        Shaped::of(ty, itn).is_some_and(|s| matches!(s.kind, ShapedKind::Tensor | ShapedKind::MemRef) && T::holds(itn, s.elem))
    }

    fn summary() -> String {
        format!("Tensor or MemRef of {} values", T::summary())
    }
}

/// `TensorRankOf<[T], [r]>`：写成 `TensorRankOf<T, r>`，秩为 `r` 的 tensor
pub struct TensorRankOf<T, const R: usize>(PhantomData<T>);

impl<T: TypeConstraint, const R: usize> TypeConstraint for TensorRankOf<T, R> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::Tensor, |s| s.rank() == Some(R))
    }

    fn summary() -> String {
        format!("{R}D tensor of {} values", T::summary())
    }
}
/// `AnyRankedTensor`
pub type AnyRankedTensor = RankedTensorOf<AnyType>;

/// `AnyUnrankedTensor`
pub struct AnyUnrankedTensor;

impl TypeConstraint for AnyUnrankedTensor {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<AnyType>(itn, ty, ShapedKind::Tensor, |s| s.shape.is_none())
    }

    fn summary() -> String {
        String::from("unranked tensor of any non-token type values")
    }
}

/// `AnyNon0RankedTensor`：秩至少为 1 的 tensor（名字同上游，带点）
pub struct AnyNon0RankedTensor;

impl TypeConstraint for AnyNon0RankedTensor {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<AnyType>(itn, ty, ShapedKind::Tensor, |s| s.rank().is_some_and(|r| r >= 1))
    }

    fn summary() -> String {
        String::from("non-0-ranked.tensor of any non-token type values")
    }
}

/// `AnyNon0RankedOrUnrankedTensor`
pub struct AnyNon0RankedOrUnrankedTensor;

impl TypeConstraint for AnyNon0RankedOrUnrankedTensor {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        AnyUnrankedTensor::holds(itn, ty) || AnyNon0RankedTensor::holds(itn, ty)
    }

    fn summary() -> String {
        String::from("non-0-ranked or unranked tensor")
    }
}

/// `StaticShapeTensorOf<[T]>`：各维都是静态的有秩 tensor
pub struct StaticShapeTensorOf<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for StaticShapeTensorOf<T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::Tensor, |s| s.is_static())
    }

    fn summary() -> String {
        format!("statically shaped tensor of {} values", T::summary())
    }
}

/// `AnyStaticShapeTensor`
pub type AnyStaticShapeTensor = StaticShapeTensorOf<AnyType>;

/// `AnySparseTensor`：带 `#sparse_tensor.encoding` 的有秩 tensor
pub struct AnySparseTensor;

impl TypeConstraint for AnySparseTensor {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<AnyType>(itn, ty, ShapedKind::Tensor, |s| s.shape.is_some() && matches!(s.extras.first().map(|&a| itn.legacy_attr(a)), Some(Attribute::Extended { ext, .. }) if &*ext.name == "sparse_tensor.encoding"))
    }

    fn summary() -> String {
        String::from("sparse tensor of any non-token type values")
    }
}

/// `MemRefOf<[T]>`：有秩的 memref
pub struct MemRefOf<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for MemRefOf<T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::MemRef, |s| s.shape.is_some())
    }

    fn summary() -> String {
        format!("memref of {} values", T::summary())
    }
}

/// `AnyMemRef`
pub type AnyMemRef = MemRefOf<AnyType>;

/// `MemRefRankOf<[T], [r]>`：写成 `MemRefRankOf<T, r>`，秩为 `r` 的 memref
pub struct MemRefRankOf<T, const R: usize>(PhantomData<T>);

impl<T: TypeConstraint, const R: usize> TypeConstraint for MemRefRankOf<T, R> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::MemRef, |s| s.rank() == Some(R))
    }

    fn summary() -> String {
        format!("{R}D memref of {} values", T::summary())
    }
}

/// `AnyShaped`：任意带形状的类型（tensor / memref / vector，有秩无秩都算）
pub struct AnyShaped;

impl TypeConstraint for AnyShaped {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        Shaped::of(ty, itn).is_some()
    }

    fn summary() -> String {
        String::from("shaped of any non-token type values")
    }
}

/// `AnyUnrankedMemRef`
pub struct AnyUnrankedMemRef;

impl TypeConstraint for AnyUnrankedMemRef {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<AnyType>(itn, ty, ShapedKind::MemRef, |s| s.shape.is_none())
    }

    fn summary() -> String {
        String::from("unranked.memref of any non-token type values")
    }
}

/// `AnyRankedOrUnrankedMemRef`
pub struct AnyRankedOrUnrankedMemRef;

impl TypeConstraint for AnyRankedOrUnrankedMemRef {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<AnyType>(itn, ty, ShapedKind::MemRef, |_| true)
    }

    fn summary() -> String {
        String::from("ranked or unranked memref of any non-token type values")
    }
}

/// `AnyNon0RankedMemRef`：秩至少为 1 的 memref（名字同上游，带点）
pub struct AnyNon0RankedMemRef;

impl TypeConstraint for AnyNon0RankedMemRef {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<AnyType>(itn, ty, ShapedKind::MemRef, |s| s.rank().is_some_and(|r| r >= 1))
    }

    fn summary() -> String {
        String::from("non-0-ranked.memref of any non-token type values")
    }
}

/// `AnyNon0RankedOrUnrankedMemRef`（`AnyTypeOf<[AnyUnrankedMemRef, AnyNon0RankedMemRef]>`）
pub type AnyNon0RankedOrUnrankedMemRef = super::types::AnyTypeOf<(AnyUnrankedMemRef, AnyNon0RankedMemRef)>;

/// `StaticShapeMemRefOf<[T]>`：各维都是静态的 memref
pub struct StaticShapeMemRefOf<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for StaticShapeMemRefOf<T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        container::<T>(itn, ty, ShapedKind::MemRef, |s| s.is_static())
    }

    fn summary() -> String {
        format!("statically shaped memref of {} values", T::summary())
    }
}

/// `AnyStaticShapeMemRef`
pub type AnyStaticShapeMemRef = StaticShapeMemRefOf<AnyType>;

/// 有秩、布局可写成步长与偏移的 memref（上游 `isStrided()`）
fn strided(itn: &Interners, ty: Ty) -> bool {
    Shaped::memref(ty, itn).is_some_and(|m| m.strides_and_offset(itn).is_some())
}

/// `AnyStridedMemRef`
pub struct AnyStridedMemRef;

impl TypeConstraint for AnyStridedMemRef {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        strided(itn, ty)
    }

    fn summary() -> String {
        String::from("strided memref of any non-token type values")
    }
}

/// `AnyStridedMemRefOfRank<r>`
pub struct AnyStridedMemRefOfRank<const R: usize>;

impl<const R: usize> TypeConstraint for AnyStridedMemRefOfRank<R> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        strided(itn, ty) && Shaped::of(ty, itn).and_then(|s| s.rank()) == Some(R)
    }

    fn summary() -> String {
        format!("strided memref of any non-token type values of rank {R}")
    }
}
