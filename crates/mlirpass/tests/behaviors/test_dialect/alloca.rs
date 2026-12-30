use mlircontext::Ty;
use mlirformat::mlir;

/// 分配一个槽（槽的类型就是元素类型；行为"可提升的分配"由测试登记）
#[mlir::op(
    "test.alloca",
    format = "attr-dict `:` type($slot)"
)]
pub struct Alloca {
    pub slot: Ty,
}
