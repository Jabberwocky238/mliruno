//! transform 方言的类型接口用作类型约束（上游 `TransformInterfaces.td`、`TransformTypes.td`），各方言的 transform 扩展共用。

use alloc::string::String;

use mlircontext::{Interners, Ty, TypeData};

use super::type_constraint::TypeConstraint;

/// 类型的名字（`transform.any_op` 等），不是方言类型时为空
fn name(itn: &Interners, ty: Ty) -> &str {
    match itn.ty_data(ty) {
        TypeData::Extended { name, .. } => itn.sym_str(*name),
        _ => "",
    }
}

/// `TransformHandleTypeInterface`：`!transform.any_op`、`!transform.op<..>`、`!transform.normalized_op<..>`
pub struct TransformHandleTypeInterface;

impl TypeConstraint for TransformHandleTypeInterface {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        matches!(name(itn, ty), "transform.any_op" | "transform.op" | "transform.normalized_op")
    }

    fn summary() -> String {
        String::from("TransformHandleTypeInterface instance")
    }
}

/// `TransformParamTypeInterface`：`!transform.any_param`、`!transform.param<..>`、`!transform.affine_map`、`!transform.type`
pub struct TransformParamTypeInterface;

impl TypeConstraint for TransformParamTypeInterface {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        matches!(name(itn, ty), "transform.any_param" | "transform.param" | "transform.affine_map" | "transform.type")
    }

    fn summary() -> String {
        String::from("TransformParamTypeInterface instance")
    }
}

/// `TransformValueHandleTypeInterface`：`!transform.any_value`
pub struct TransformValueHandleTypeInterface;

impl TypeConstraint for TransformValueHandleTypeInterface {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        name(itn, ty) == "transform.any_value"
    }

    fn summary() -> String {
        String::from("TransformValueHandleTypeInterface instance")
    }
}
