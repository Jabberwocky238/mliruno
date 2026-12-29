use super::*;

/// linalg op 函数体的终结符：`linalg.yield %a, %b : f32, f32`
#[mlir::op(
    "linalg.yield",
    format = "attr-dict ($values^ `:` type($values))?",
    traits(Pure, IsTerminator, ReturnLike, AnyType(values)),
    verify(LinalgYield(values))
)]
pub struct Yield {
    pub values: Vec<ValueId>,
}
