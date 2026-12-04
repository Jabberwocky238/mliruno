#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.value_as_shape`: Returns value as a shape
///
/// The operations takes a ValueShape and returns a Shape corresponding to the
/// value.  If the input value cannot be shape (e.g., not a 1D tensor of
/// integral value representing sizes) then this propagages the error shape.
/// E.g.,
///
/// ```mlir
/// // The following
/// %0 = arith.constant dense<[1,2]> : tensor<2xi32>
/// %shape = shape.value_as_shape %0 : tensor<2xi32> -> !shape.shape
/// // is equivalent to
/// %shape' = shape.const_shape [1, 2] : !shape.shape
/// ```
///
/// This operation is the complement of `shape_of` wrt ValueShape values.
#[mlir::op("shape.value_as_shape", format = "$arg attr-dict `:` type($arg) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ValueAsShapeOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'a>,
    pub result: Type<'a>,
}
