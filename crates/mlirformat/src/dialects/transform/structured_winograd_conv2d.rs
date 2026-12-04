#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Winograd Conv2D algorithm will convert linalg Conv2D operation into batched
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
/// #### Return modes:
///
/// This operation produces a silenceable failure if `target` is unsupported.
/// Otherwise, the operation succeeds and returns a handle of the sequence that
/// replaces the original convolution.
#[mlir::op("transform.structured.winograd_conv2d", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct WinogradConv2DOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i32")]
    pub fmr: WinogradConv2DFmr,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
