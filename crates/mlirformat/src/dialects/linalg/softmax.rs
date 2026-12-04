#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `linalg.softmax`: Softmax operator
///
/// linalg.softmax computes a numerically stable version of softmax.
///
/// For a given input tensor and a specified dimension `d`, compute:
///   1. the max `m` along that dimension `d`
///   2. f(x) = exp(x - m)
///   3. sum f(x) along dimension d to get l(x).
///   4. compute the final result f(x) / l(x).
///
/// This is an aggregate linalg operation that further reduces to a small DAG of
/// structured operations.
///
/// Warning: Regarding the tiling capabilities, the implementation doesn't
/// check that the provided dimensions make sense. This is the responsability
/// of the transformation calling the tiling to ensure that the provided
/// sizes for each dimension make sense with respect to the semantic of
/// softmax.
#[mlir::op("linalg.softmax", format = "attr-dict `dimension` `(` $dimension `)` `ins` `(` $input `:` type($input) `)` `outs` `(` $output `:` type($output) `)` (`->` type($result)^)?", results(result), effects(custom), ods("dimension" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct SoftmaxOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(output_ty)]
    pub output: ValueId,
    #[attr(int = "i64")]
    pub dimension: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub output_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}
