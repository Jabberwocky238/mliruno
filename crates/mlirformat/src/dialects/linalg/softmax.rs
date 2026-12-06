use super::*;

#[mlir::op(
    "linalg.softmax",
    format = "attr-dict `dimension` `(` $dimension `)` `ins` `(` $input `:` type($input) `)` `outs` `(` $output `:` type($output) `)` (`->` type($result)^)?",
    results(result)
)]
pub struct SoftmaxOp {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(output_ty)]
    pub output: ValueId,
    #[attr(int = "i64")]
    pub dimension: Attribute<'static>,
    pub input_ty: Type<'static>,
    pub output_ty: Type<'static>,
    pub result: Vec<Type<'static>>,
}
