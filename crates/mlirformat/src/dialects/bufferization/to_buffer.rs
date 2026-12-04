#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `bufferization.to_buffer`: cast a tensor-like type to buffer-like type
///
/// An operation that returns the future buffer of a `tensor`.
///
/// ```mlir
/// // Result type is memref<4x?xf32, #layout, 0>
/// %m = bufferization.to_buffer %t : tensor<4x?xf32> to memref<4x?xf32, #layout, 0>
/// ```
///
/// This operation is a specialized variant of the built-in
/// `unrealized_conversion_cast` and is used to make sure that the IR stays
/// valid at any point during the bufferization.
///
/// The `read_only` attribute can optionally be set, indicating to the
/// bufferization that the buffer returned by this op (or an alias created from
/// the returned buffer) will not be written to.
#[mlir::op("bufferization.to_buffer", format = "$tensor (`read_only` $read_only^)? attr-dict `:` type($tensor) `to` type($buffer)", results(buffer), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultElementType, SameOperandsAndResultShape), effects(), ods("read_only" = C::Unit))]
pub struct ToBufferOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub read_only: bool,
    pub tensor_ty: Type<'a>,
    pub buffer: Type<'a>,
}
