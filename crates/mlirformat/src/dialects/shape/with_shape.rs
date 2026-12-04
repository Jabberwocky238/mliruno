#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.with_shape`: Returns ValueShape with given shape
///
/// Returns ValueShape with the shape updated to match the shape operand. That
/// is a new ValueShape tuple is created with value equal to `operand`'s
/// value and shape equal to `shape`. If the ValueShape and given `shape` are
/// non-conformant, then the returned ValueShape will represent an error of
/// this mismatch. Similarly if either inputs are in an error state, then an
/// error is propagated.
///
/// Usage:
///   %0 = shape.with_shape %1, %2 : tensor<...>, !shape.shape
///
/// This is used, for example, where one combines shape function calculations
/// and/or call one shape function from another. E.g.,
///
/// ```mlir
/// func.func @shape_foobah(%a: !shape.value_shape,
///                    %b: !shape.value_shape,
///                    %c: !shape.value_shape) -> !shape.shape {
///   %0 = call @shape_foo(%a, %b) :
///     (!shape.value_shape, !shape.value_shape) -> !shape.shape
///   %1 = shape.with_shape %b, %0 : !shape.value_shape, !shape.shape
///   %2 = call @shape_bah(%c, %1) :
///     (!shape.value_shape, !shape.value_shape) -> !shape.shape
///   return %2 : !shape.shape
/// }
/// ```
///
/// This op need not be a refinement of the shape. In non-error cases the input
/// ValueShape's value and shape are conformant and so too for the output, but
/// the result may be less specified than `operand`'s shape as `shape` is
/// merely used to construct the new ValueShape. If join behavior is desired
/// then a join op should be used.
#[mlir::op("shape.with_shape", format = "$operand `,` $shape attr-dict `:` type($operand) `,` type($shape)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct WithOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub operand_ty: Type<'a>,
    pub shape_ty: Type<'a>,
    #[dtype(is = "!shape.value_shape")]
    pub result: Type<'a>,
}
