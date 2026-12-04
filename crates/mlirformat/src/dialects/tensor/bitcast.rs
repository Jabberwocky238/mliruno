#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from tensor.gen.rs ----

/// `tensor.bitcast`: tensor bitcast operation
///
/// Bitcast a tensor from one type to another type of equivalent element width.
/// If both are ranked, then the rank should be the same and static dimensions
/// should match.
///
/// Example:
///
/// ```mlir
/// // Bitcast from unsigned to signed or signless integer.
/// %2 = tensor.bitcast %1 : tensor<4xui32> to tensor<4xi32>
/// ```
#[mlir::op("tensor.bitcast", format = "$source attr-dict `:` type($source) `to` type($dest)", results(dest), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct BitcastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}
