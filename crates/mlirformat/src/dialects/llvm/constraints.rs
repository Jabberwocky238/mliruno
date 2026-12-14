//! llvm 方言自己的类型约束（`LLVMOpBase.td` 里只有本方言用的），写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3），
//! 名字同 ODS，summary 逐字同上游。

#![allow(non_camel_case_types)]

use alloc::string::String;

use mlircontext::Type;

use crate::{LLVM_AnyAggregate, LLVM_Type, TypeConstraint};

/// `!llvm.<名字>` 类型的名字
fn llvm_name<'t>(ty: &'t Type<'_>) -> Option<&'t str> {
    ty.extended()?.name.strip_prefix("llvm.")
}

/// `Token`（CommonTypeConstraints.td）：`!llvm.token` / builtin token
pub struct Token;

impl TypeConstraint for Token {
    fn holds(ty: &Type<'_>) -> bool {
        *ty == Type::Token || llvm_name(ty) == Some("token")
    }

    fn summary() -> String {
        String::from("token")
    }
}

/// `LLVM_MetadataType`
pub struct LLVM_MetadataType;

impl TypeConstraint for LLVM_MetadataType {
    fn holds(ty: &Type<'_>) -> bool {
        llvm_name(ty) == Some("metadata")
    }

    fn summary() -> String {
        String::from("LLVM metadata type")
    }
}

/// `LLVM_AnyNonAggregate`：LLVM 兼容、不是结构体 / 数组
pub struct LLVM_AnyNonAggregate;

impl TypeConstraint for LLVM_AnyNonAggregate {
    fn holds(ty: &Type<'_>) -> bool {
        LLVM_Type::holds(ty) && !LLVM_AnyAggregate::holds(ty)
    }

    fn summary() -> String {
        String::from("LLVM-compatible non-aggregate type")
    }
}

/// `LLVM_LoadableType`（上游 `isLoadableType`）：有大小的 LLVM 类型——不是 void、函数、不透明结构体
pub struct LLVM_LoadableType;

impl TypeConstraint for LLVM_LoadableType {
    fn holds(ty: &Type<'_>) -> bool {
        if !LLVM_Type::holds(ty) || matches!(llvm_name(ty), Some("void" | "func" | "label" | "metadata")) || *ty == Type::Token || llvm_name(ty) == Some("token") {
            return false;
        }
        let opaque = llvm_name(ty) == Some("struct") && ty.extended().and_then(|e| e.body.as_deref()).is_some_and(|b| b.contains("opaque"));
        !opaque
    }

    fn summary() -> String {
        String::from("LLVM type with size")
    }
}
