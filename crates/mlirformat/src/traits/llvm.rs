//! LLVM 方言的类型约束（上游 `LLVMOpBase.td`），llvm、nvvm、rocdl 等共用，名字同 ODS。

#![allow(non_camel_case_types)]

use alloc::{format, string::String};
use core::marker::PhantomData;

use mlircontext::{FloatKind, Context, ShapedKind, Signedness, Ty, TypeData};

use super::type_constraint::{AnyTypeOf, TypeConstraint};
use crate::shaped::Shaped;
use crate::Body;

/// `!llvm.<名字>` 类型的名字（不是 llvm 方言类型时为 `None`）
fn llvm_name(ctx: &Context, ty: Ty) -> Option<&str> {
    match ctx.ty_data(ty) {
        TypeData::Extended { name, .. } => ctx.sym_str(*name).strip_prefix("llvm."),
        _ => None,
    }
}

/// 上游 `isCompatibleFloatingPointType`
fn llvm_float(ctx: &Context, ty: Ty) -> bool {
    matches!(ctx.ty_data(ty), TypeData::Float(FloatKind::BF16 | FloatKind::F16 | FloatKind::F32 | FloatKind::F64 | FloatKind::F80 | FloatKind::F128)) || llvm_name(ctx, ty) == Some("ppc_fp128")
}

/// 上游 `isCompatibleVectorType`：一维 vector，元素是无符号性整数、llvm 浮点或指针
fn llvm_vector(ctx: &Context, ty: Ty) -> bool {
    Shaped::of(ty, ctx).is_some_and(|s| {
        s.kind == ShapedKind::Vector
            && s.rank() == Some(1)
            && (matches!(ctx.ty_data(s.elem), TypeData::Integer { signedness: Signedness::Signless, .. }) || llvm_float(ctx, s.elem) || llvm_name(ctx, s.elem) == Some("ptr"))
    })
}

/// `LLVM_Type`：上游 `isCompatibleOuterType`
pub struct LLVM_Type;

impl TypeConstraint for LLVM_Type {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        match ctx.ty_data(ty) {
            TypeData::Integer { signedness, .. } => *signedness == Signedness::Signless,
            TypeData::Token => true,
            TypeData::Shaped { kind, shape, .. } => *kind == ShapedKind::Vector && shape.as_ref().is_some_and(|d| d.len() == 1),
            TypeData::Extended { .. } => matches!(llvm_name(ctx, ty), Some("array" | "byte" | "func" | "label" | "metadata" | "ppc_fp128" | "ptr" | "struct" | "target" | "void" | "x86_amx")),
            _ => llvm_float(ctx, ty),
        }
    }

    fn summary() -> String {
        String::from("LLVM dialect-compatible type")
    }
}

/// `LLVM_AnyFloat`
pub struct LLVM_AnyFloat;

impl TypeConstraint for LLVM_AnyFloat {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        llvm_float(ctx, ty)
    }

    fn summary() -> String {
        String::from("floating point LLVM type")
    }
}

/// `LLVM_AnyPointer`：`!llvm.ptr`、`!llvm.ptr<N>`
pub struct LLVM_AnyPointer;

impl TypeConstraint for LLVM_AnyPointer {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        llvm_name(ctx, ty) == Some("ptr")
    }

    fn summary() -> String {
        String::from("LLVM pointer type")
    }
}

/// `LLVM_PointerInAddressSpace<N>`：地址空间为 `N` 的指针（`!llvm.ptr` 即 0）
pub struct LLVM_PointerInAddressSpace<const N: u32>;

impl<const N: u32> TypeConstraint for LLVM_PointerInAddressSpace<N> {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        let Some(body) = Body::of_ty(ctx, ty, "llvm.ptr") else { return false };
        let space = match body.trim() {
            "" => Some(0),
            b => b.strip_prefix('<').and_then(|b| b.strip_suffix('>')).and_then(|n| n.trim().parse::<u32>().ok()),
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
    fn holds(ctx: &Context, ty: Ty) -> bool {
        llvm_name(ctx, ty) == Some("struct")
    }

    fn summary() -> String {
        String::from("LLVM structure type")
    }
}

/// `LLVM_AnyAggregate`：struct 或 array
pub struct LLVM_AnyAggregate;

impl TypeConstraint for LLVM_AnyAggregate {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        matches!(llvm_name(ctx, ty), Some("struct" | "array"))
    }

    fn summary() -> String {
        String::from("LLVM aggregate type")
    }
}

/// `LLVM_AnyVector`
pub struct LLVM_AnyVector;

impl TypeConstraint for LLVM_AnyVector {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        llvm_vector(ctx, ty)
    }

    fn summary() -> String {
        String::from("LLVM dialect-compatible vector type")
    }
}

/// `LLVM_VectorOf<T>`：元素满足 `T` 的 llvm 向量
pub struct LLVM_VectorOf<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for LLVM_VectorOf<T> {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        llvm_vector(ctx, ty) && T::holds(ctx, Shaped::elem_of(ty, ctx))
    }

    fn summary() -> String {
        format!("LLVM dialect-compatible vector of {}", T::summary())
    }
}

/// `LLVM_ScalarOrVectorOf<T>`
pub type LLVM_ScalarOrVectorOf<T> = AnyTypeOf<(T, LLVM_VectorOf<T>)>;
