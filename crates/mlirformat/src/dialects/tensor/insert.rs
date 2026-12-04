#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.insert`: element insertion operation
///
/// The `tensor.insert` op inserts a scalar into a ranked tensor `dest` as
/// specified by the operation's indices.
///
/// It returns a copy of `dest` with the indexed position updated to the value
/// of `scalar`.
///
/// The arity of `indices `must match the rank of the tensor `dest`. All
/// indices should be of `index` type.
///
/// Example:
///
/// ```mlir
/// %4 = tensor.insert %t into %dest[%1, %2] : tensor<4x4xi32>
/// %5 = tensor.insert %rt into %dest[%1, %2] : tensor<?x?xi32>
/// ```
#[mlir::op("tensor.insert", asm_name = "inserted", format = "$scalar `into` $dest `[` $indices `]` attr-dict `:` type($dest)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Tensor]))]
pub struct InsertOp<'a> {
    #[slot(scalar_ty)]
    pub scalar: ValueId,
    #[slot(result)]
    pub dest: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[dtype(el = result)]
    pub scalar_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub result: Type<'a>,
}
