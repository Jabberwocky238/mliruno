use mlircontext::ValueId;
use mlirformat::mlir;

/// trait 位 `ReturnLike`：把值交回 region 外
#[mlir::op(
    "test.ret",
    format = "$value attr-dict `:` type($value)",
    traits(IsTerminator, ReturnLike)
)]
pub struct Ret {
    pub value: ValueId,
}
