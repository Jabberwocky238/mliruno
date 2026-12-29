//! memref 的类型约束（上游 `CommonTypeConstraints.td`）。

use alloc::{format, string::String};
use core::marker::PhantomData;

use mlircontext::{Interners, ShapedKind, Ty};

use super::type_constraint::{AnyType, AnyTypeOf, TypeConstraint};
use super::shaped::container;
use crate::shaped::Shaped;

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
pub type AnyNon0RankedOrUnrankedMemRef = AnyTypeOf<(AnyUnrankedMemRef, AnyNon0RankedMemRef)>;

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
