//! transform 方言的类型；参数、写法同上游 ODS。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, Ty};

use crate::mlir;

/// 选项的值取第 `index` 个动态选项
#[mlir::attr(
    "transform.param_operand",
    format = "`<` `index` `=` $index `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ParamOperand {
    /// `i64` 整数
    pub index: Attr,
}

/// 仿射映射参数
#[mlir::ty("transform.affine_map")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AffineMapParamType;

/// 任意 op 的句柄
#[mlir::ty("transform.any_op")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnyOpType;

/// 任意参数
#[mlir::ty("transform.any_param")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnyParamType;

/// 任意值的句柄
#[mlir::ty("transform.any_value")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnyValueType;

/// 满足若干范式的 op 的句柄
#[mlir::ty(
    "transform.normalized_op",
    format = "`<` $normal_forms `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedOpType {
    pub normal_forms: Vec<Attr>,
}

/// 名为 `name` 的 op 的句柄
#[mlir::ty(
    "transform.op",
    format = "`<` $name `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationType {
    pub name: String,
}

/// 类型为 `ty` 的参数
#[mlir::ty(
    "transform.param",
    format = "`<` $ty `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParamType {
    pub ty: Ty,
}

/// 类型参数
#[mlir::ty("transform.type")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TypeParamType;
