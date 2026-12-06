use super::*;

/// linalg op 函数体的终结符：`linalg.yield %a, %b : f32, f32`
#[mlir::op(
    "linalg.yield",
    format = "attr-dict ($values^ `:` type($values))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike)
)]
pub struct Yield {
    #[slot(types)]
    pub values: Vec<ValueId>,
    pub types: Vec<Type<'static>>,
}
