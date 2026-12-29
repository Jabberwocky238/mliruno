
use mlircontext::Ty;

use crate::{ApInt, mlir};

/// 整数的取值范围 `[lower, upper)`：`#llvm.constant_range<i32, 0, 32>`
#[mlir::attr(
    "llvm.constant_range",
    format = "`<` $ty `,` sized_int($lower, ref($ty)) `,` sized_int($upper, ref($ty)) `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct ConstantRange {
    /// 两端的类型
    pub ty: Ty,
    pub lower: ApInt,
    pub upper: ApInt,
}

impl Default for ConstantRange {
    fn default() -> Self {
        Self { ty: Ty::I1, lower: ApInt::zero(1), upper: ApInt::zero(1) }
    }
}
