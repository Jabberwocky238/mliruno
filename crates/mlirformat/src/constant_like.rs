//! 常量 op 的值（MLIR `ConstantLike`）：常量类 op 的结构体实现，pass 层的常量查询只经它取值

use mlircontext::{Attribute, Op};

/// 常量 op（`arith.constant`、`llvm.mlir.constant`、`index.constant`、`index.bool.constant`）：值属性
pub trait ConstantLike<'a>: Op<'a> {
    fn value(&self) -> &Attribute<'static>;
}
