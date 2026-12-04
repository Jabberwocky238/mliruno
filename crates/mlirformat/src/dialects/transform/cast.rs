#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("transform.cast", format = "$input attr-dict `:` type($input) `to` type($output)", results(output), traits(TransformEachOpTrait), effects(custom))]
pub struct CastOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}
