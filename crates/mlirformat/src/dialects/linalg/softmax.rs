use super::*;

#[mlir::op(
    "linalg.softmax",
    format = "attr-dict `dimension` `(` $dimension `)` `ins` `(` $input `:` type($input) `)` `outs` `(` $output `:` type($output) `)` (`->` type($result)^)?",
)]
pub struct SoftmaxOp {
    pub input: ValueId,
    pub output: ValueId,
    #[attr(int = "i64")]
    pub dimension: Attribute<'static>,
    pub result: Vec<Type<'static>>,
}
