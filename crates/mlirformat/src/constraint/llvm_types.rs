//! LLVM 方言的类型约束（上游 `LLVMOpBase.td`），llvm、nvvm、rocdl 等共用，名字同 ODS。

#![allow(non_camel_case_types)]

use alloc::{format, string::String};
use core::marker::PhantomData;

use mlircontext::{FloatKind, ShapedKind, Signedness, Type};

use super::types::{AnyTypeOf, TypeConstraint};

/// `!llvm.<名字>` 类型的名字（不是 llvm 方言类型时为 `None`）
fn llvm_name<'t>(ty: &'t Type<'_>) -> Option<&'t str> {
    ty.extended()?.name.strip_prefix("llvm.")
}

/// 上游 `isCompatibleFloatingPointType`
fn llvm_float(ty: &Type<'_>) -> bool {
    matches!(ty, Type::Float(FloatKind::BF16 | FloatKind::F16 | FloatKind::F32 | FloatKind::F64 | FloatKind::F80 | FloatKind::F128)) || llvm_name(ty) == Some("ppc_fp128")
}

/// 上游 `isCompatibleVectorType`：一维 vector，元素是无符号性整数、llvm 浮点或指针
fn llvm_vector(ty: &Type<'_>) -> bool {
    ty.shaped().is_some_and(|s| {
        s.kind == ShapedKind::Vector
            && s.shape.as_ref().is_some_and(|d| d.len() == 1)
            && (matches!(&*s.elem, Type::Integer { signedness: Signedness::Signless, .. }) || llvm_float(&s.elem) || llvm_name(&s.elem) == Some("ptr"))
    })
}

/// `LLVM_Type`：上游 `isCompatibleOuterType`
pub struct LLVM_Type;

impl TypeConstraint for LLVM_Type {
    fn holds(ty: &Type<'_>) -> bool {
        match ty {
            Type::Integer { signedness, .. } => *signedness == Signedness::Signless,
            Type::Token => true,
            Type::Shaped(s) => s.kind == ShapedKind::Vector && s.shape.as_ref().is_some_and(|d| d.len() == 1),
            Type::Extended(_) => matches!(llvm_name(ty), Some("array" | "byte" | "func" | "label" | "metadata" | "ppc_fp128" | "ptr" | "struct" | "target" | "void" | "x86_amx")),
            _ => llvm_float(ty),
        }
    }

    fn summary() -> String {
        String::from("LLVM dialect-compatible type")
    }
}

/// `LLVM_AnyFloat`
pub struct LLVM_AnyFloat;

impl TypeConstraint for LLVM_AnyFloat {
    fn holds(ty: &Type<'_>) -> bool {
        llvm_float(ty)
    }

    fn summary() -> String {
        String::from("floating point LLVM type")
    }
}

/// `LLVM_AnyPointer`：`!llvm.ptr`、`!llvm.ptr<N>`
pub struct LLVM_AnyPointer;

impl TypeConstraint for LLVM_AnyPointer {
    fn holds(ty: &Type<'_>) -> bool {
        llvm_name(ty) == Some("ptr")
    }

    fn summary() -> String {
        String::from("LLVM pointer type")
    }
}

/// `LLVM_PointerInAddressSpace<N>`：地址空间为 `N` 的指针（`!llvm.ptr` 即 0）
pub struct LLVM_PointerInAddressSpace<const N: u32>;

impl<const N: u32> TypeConstraint for LLVM_PointerInAddressSpace<N> {
    fn holds(ty: &Type<'_>) -> bool {
        let Some(e) = ty.extended().filter(|_| llvm_name(ty) == Some("ptr")) else { return false };
        let space = match e.body.as_deref().map(str::trim) {
            None | Some("") => Some(0),
            Some(b) => b.strip_prefix('<').and_then(|b| b.strip_suffix('>')).and_then(|n| n.trim().parse::<u32>().ok()),
        };
        space == Some(N)
    }

    fn summary() -> String {
        format!("LLVM pointer in address space {N}")
    }
}

/// `LLVM_AnyStruct`
pub struct LLVM_AnyStruct;

impl TypeConstraint for LLVM_AnyStruct {
    fn holds(ty: &Type<'_>) -> bool {
        llvm_name(ty) == Some("struct")
    }

    fn summary() -> String {
        String::from("LLVM structure type")
    }
}

/// `LLVM_AnyAggregate`：struct 或 array
pub struct LLVM_AnyAggregate;

impl TypeConstraint for LLVM_AnyAggregate {
    fn holds(ty: &Type<'_>) -> bool {
        matches!(llvm_name(ty), Some("struct" | "array"))
    }

    fn summary() -> String {
        String::from("LLVM aggregate type")
    }
}

/// `LLVM_AnyVector`
pub struct LLVM_AnyVector;

impl TypeConstraint for LLVM_AnyVector {
    fn holds(ty: &Type<'_>) -> bool {
        llvm_vector(ty)
    }

    fn summary() -> String {
        String::from("LLVM dialect-compatible vector type")
    }
}

/// `LLVM_VectorOf<T>`：元素满足 `T` 的 llvm 向量
pub struct LLVM_VectorOf<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for LLVM_VectorOf<T> {
    fn holds(ty: &Type<'_>) -> bool {
        llvm_vector(ty) && T::holds(ty.element_type())
    }

    fn summary() -> String {
        format!("LLVM dialect-compatible vector of {}", T::summary())
    }
}

/// `LLVM_ScalarOrVectorOf<T>`
pub type LLVM_ScalarOrVectorOf<T> = AnyTypeOf<(T, LLVM_VectorOf<T>)>;
