#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Vectorize to a target independent n-D vector abstraction.
/// This operation is an exposition to the transform dialect of the affine-super-vectorize pass.
/// To make its usage easier, it ignores inputs which are children of an affine.for op (itself excluded),
/// this way the matcher can be simpler.
///
/// This operation may generate operations from the vector dialect.
///
/// Example:
/// ```text
/// %0 = transform.structured.match ops{["affine.for"]} in %arg1 : (!transform.any_op) -> !transform.any_op
/// transform.affine.super_vectorize %0 [8, 16] fastest_varying_pattern=[1,0] vectorize_reductions=true : !transform.any_op
/// ```
#[mlir::op("transform.affine.super_vectorize", format = "$target $vector_sizes (`fastest_varying_pattern` `=` $fastest_varying_pattern^)? (`vectorize_reductions` `=` $vectorize_reductions^)? attr-dict `:` type($target)")]
pub struct SuperVectorizeOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(dense = "i64")]
    pub vector_sizes: Attribute<'a>,
    #[attr(dense = "i64")]
    pub fastest_varying_pattern: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub vectorize_reductions: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
}
