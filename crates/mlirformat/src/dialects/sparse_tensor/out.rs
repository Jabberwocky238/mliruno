#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.out`: Outputs a sparse tensor to the given destination
///
/// Outputs the contents of a sparse tensor to the destination defined by an
/// opaque pointer provided by `dest`. For targets that have access to a file
/// system, for example, this pointer may specify a filename (or file) for output.
/// The form of the operation is kept deliberately very general to allow for
/// alternative implementations in the future, such as sending the contents to
/// a buffer defined by a pointer.
///
/// Note that this operation is "impure" in the sense that its behavior
/// is solely defined by side-effects and not SSA values.
///
/// Example:
///
/// ```mlir
/// sparse_tensor.out %t, %dest : tensor<1024x1024xf64, #CSR>, !Dest
/// ```
#[mlir::op("sparse_tensor.out", format = "$tensor `,` $dest attr-dict `:` type($tensor) `,` type($dest)", kinds(operands = [K::Tensor, K::Any]))]
pub struct OutOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    pub tensor_ty: Type<'a>,
    pub dest_ty: Type<'a>,
}
