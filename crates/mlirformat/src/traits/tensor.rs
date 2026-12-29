//! tensor 的类型约束（上游 `CommonTypeConstraints.td`、`SparseTensorAttrDefs.td`）。

use alloc::{format, string::String};
use core::marker::PhantomData;

use mlircontext::{Interners, ShapedKind, Ty};

use super::type_constraint::{AnyType, TypeConstraint};
use super::shaped::container;
use crate::Body;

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
        container::<AnyType>(itn, ty, ShapedKind::Tensor, |s| s.shape.is_some() && s.extras.first().is_some_and(|&a| Body::name(itn, a) == Some("sparse_tensor.encoding")))
    }

    fn summary() -> String {
        String::from("sparse tensor of any non-token type values")
    }
}
