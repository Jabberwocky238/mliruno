//! complex 的类型约束（上游 `CommonTypeConstraints.td`）。

use alloc::{format, string::String};
use core::marker::PhantomData;

use mlircontext::{Interners, Ty, TypeData};

use super::type_constraint::TypeConstraint;

/// `AnyComplex`
pub struct AnyComplex;

impl TypeConstraint for AnyComplex {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        matches!(itn.ty_data(ty), TypeData::Complex(_))
    }

    fn summary() -> String {
        String::from("complex-type")
    }
}

/// `Complex<T>`：元素满足 `T` 的 complex
pub struct Complex<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for Complex<T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        matches!(itn.ty_data(ty), TypeData::Complex(e) if T::holds(itn, *e))
    }

    fn summary() -> String {
        format!("complex type with {} elements", T::summary())
    }
}
