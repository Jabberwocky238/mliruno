#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.print`: Prints a sparse tensor (for testing and debugging)
///
/// Prints the individual components of a sparse tensors (the positions,
/// coordinates, and values components) to stdout for testing and debugging
/// purposes. This operation lowers to just a few primitives in a light-weight
/// runtime support to simplify supporting this operation on new platforms.
///
/// Example:
///
/// ```mlir
/// sparse_tensor.print %tensor : tensor<1024x1024xf64, #CSR>
/// ```
#[mlir::op("sparse_tensor.print", format = "$tensor attr-dict `:` type($tensor)", kinds(operands = [K::Tensor]))]
pub struct PrintOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub tensor_ty: Type<'a>,
}
