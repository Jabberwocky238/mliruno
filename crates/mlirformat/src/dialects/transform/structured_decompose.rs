#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Decomposes higher-dimensional convolution ops into lower-dimensional
/// equivalents when possible. This operates on both named ops and equivalent
/// `linalg.generic` ops that have convolution-like structure (as determined
/// by `inferConvolutionDims`).
///
/// The transformation always attempts to specialize the result back to a named
/// op when possible.
///
/// #### Return modes
///
/// This operation ignores non-Linalg ops and drops them in the return.
/// If all the operations referred to by the `target` handle decompose
/// properly, the transform succeeds. Otherwise the transform produces a
/// silenceable failure. The return handle points to only the subset of
/// successfully produced computational operations, which can be empty.
#[mlir::op("transform.structured.decompose", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct DecomposeOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
