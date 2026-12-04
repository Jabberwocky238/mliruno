#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.new`: Materializes a new sparse tensor from given source
///
/// Materializes a sparse tensor with contents taken from an opaque pointer
/// provided by `source`. For targets that have access to a file system,
/// for example, this pointer may be a filename (or file) of a sparse
/// tensor in a particular external storage format. The form of the operation
/// is kept deliberately very general to allow for alternative implementations
/// in the future, such as pointers to buffers or runnable initialization
/// code. The operation is provided as an anchor that materializes a properly
/// typed sparse tensor with inital contents into a computation.
///
/// Reading in a symmetric matrix will result in just the lower/upper triangular
/// part of the matrix (so that only relevant information is stored). Proper
/// symmetry support for operating on symmetric matrices is still TBD.
///
/// Example:
///
/// ```mlir
/// sparse_tensor.new %source : !Source to tensor<1024x1024xf64, #CSR>
/// ```
#[mlir::op("sparse_tensor.new", format = "$source attr-dict `:` type($source) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Tensor]))]
pub struct NewOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}
