use super::*;

/// linalg op 函数体的终结符：`linalg.yield %a, %b : f32, f32`
#[mlir::op(
    "linalg.yield",
    format = "attr-dict ($values^ `:` type($values))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike, AnyType(values), LinalgYield(values))
)]
pub struct Yield {
    pub values: Vec<ValueId>,
}
