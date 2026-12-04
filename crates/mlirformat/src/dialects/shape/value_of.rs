#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.value_of`: Returns value of a !shape.value_shape operand
///
/// The operation takes !shape.value_shape, a.k.a. (value, shape) tuple as an
/// argument, and returns its value. The behavior is undefined for unknown and
/// invalid arguments.
#[mlir::op("shape.value_of", format = "$arg attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ValueOfOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[dtype(is = "!shape.value_shape")]
    pub arg_ty: Type<'a>,
    pub result: Type<'a>,
}
