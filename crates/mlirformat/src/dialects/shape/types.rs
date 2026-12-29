//! shape 方言的类型；参数、写法同上游 ODS。

use crate::mlir;

/// 形状
#[mlir::ty("shape.shape")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShapeType;

/// 一维的大小
#[mlir::ty("shape.size")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SizeType;

/// 值与它的形状
#[mlir::ty("shape.value_shape")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ValueShapeType;

/// 形状约束成立的凭证
#[mlir::ty("shape.witness")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WitnessType;
