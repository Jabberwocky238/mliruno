//! 不分容器种类的有形状类型约束；`T` 是元素的约束（元组为任一），vector / tensor / memref 各文件同。

use alloc::{format, string::String};
use core::marker::PhantomData;

use mlircontext::{Interners, ShapedKind, Ty};

use super::type_constraint::TypeConstraint;
use crate::shaped::Shaped;

/// `ty` 是 `kind` 种的容器、满足 `more`，且元素满足 `T`
pub(super) fn container<T: TypeConstraint>(itn: &Interners, ty: Ty, kind: ShapedKind, more: impl Fn(&Shaped<'_>) -> bool) -> bool {
    Shaped::of(ty, itn).is_some_and(|s| s.kind == kind && more(&s) && T::holds(itn, s.elem))
}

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
