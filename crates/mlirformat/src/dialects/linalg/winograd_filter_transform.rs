#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `linalg.winograd_filter_transform`: Winograd filter transform operator
///
/// Winograd Conv2D algorithm will convert linalg Conv2D operator into batched
/// matrix multiply. Before the matrix multiply, it will convert filter and
/// input into a format suitable for batched matrix multiply. After the matrix
/// multiply, it will convert output to the final result tensor.
///
/// The algorithm F(m x m, r x r) is
///
/// Y = A^T x [(G x g x G^T) @ (B^T x d x B)] x A
///
/// The size of output Y is m x m. The size of filter g is r x r. The size of
/// input d is (m + r - 1) x (m + r - 1). A^T, A, G^T, G, B^T, and B are
/// transformation matrices.
///
/// This operator is defined to represent the high level concept of filter
/// transformation (G x g x G^T) in the Winograd Conv2D algorithm.
#[mlir::op("linalg.winograd_filter_transform", format = "attr-dict `fmr` `(` $fmr `)` `ins` `(` $filter `:` type($filter) `)` `outs` `(` $output `:` type($output) `)` `->` type($result)", results(result), ods("fmr" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2]) }), kinds(operands = [K::Tensor, K::Tensor], results = [K::Tensor]))]
pub struct WinogradFilterTransformOp<'a> {
    #[slot(filter_ty)]
    pub filter: ValueId,
    #[slot(output_ty)]
    pub output: ValueId,
    #[attr(int = "i32")]
    pub fmr: WinogradConv2DFmr,
    pub filter_ty: Type<'a>,
    pub output_ty: Type<'a>,
    pub result: Type<'a>,
}
