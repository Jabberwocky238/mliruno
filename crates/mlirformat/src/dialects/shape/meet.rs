#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.meet`: Returns the least general shape or size of its operands
///
/// An operation that computes the least general shape or dim of input operands.
/// This effectively asserts that corresponding static dimensions are equal.
/// The behavior is to match each element of the shape/size and propagate the
/// most restrictive information, returning an invalid shape if there are
/// contradictory requirements. E.g., using pseudo code
///
/// ```text
/// shape.meet([*], [*]) -> [*]
/// shape.meet([*], [1, ?]) -> [1, ?]
/// shape.meet([1, 2], [1, ?]) -> [1, 2]
/// shape.meet([*], [1, 2]) -> [1, 2]
/// shape.meet([], []) -> []
/// shape.meet([], [*]) -> []
/// shape.meet([], [?, ?]) -> [invalid]
/// shape.meet([1, ?], [2, ?, ?]) -> [invalid]
/// ```
///
/// `shape.meet` also allows specifying an optional error string, that may be
/// used to return an error to the user upon mismatch of dimensions.
///
/// ```mlir
/// %c = shape.meet %a, %b, error="<reason>" : !shape.shape, !shape.shape -> !shape.shape
/// ```
#[mlir::op("shape.meet", format = "$arg0 `,` $arg1 (`,` `error` `=` $error^)? attr-dict `:` type($arg0) `,` type($arg1) `->` type($result)", results(result), traits(IsCommutative), ods("error" = C::Str))]
pub struct MeetOp<'a> {
    #[slot(arg0_ty)]
    pub arg0: ValueId,
    #[slot(arg1_ty)]
    pub arg1: ValueId,
    pub error: Option<Attribute<'a>>,
    pub arg0_ty: Type<'a>,
    pub arg1_ty: Type<'a>,
    pub result: Type<'a>,
}
