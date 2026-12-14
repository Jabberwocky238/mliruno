use super::*;

#[mlir::op(
    "linalg.softmax",
    format = "attr-dict `dimension` `(` $dimension `)` `ins` `(` $input `:` type($input) `)` `outs` `(` $output `:` type($output) `)` (`->` type($result)^)?",
    traits(HasRecursiveMemoryEffects, Reads(input), Writes(input), Reads(output), Writes(output))
)]
pub struct SoftmaxOp {
    pub input: ValueId,
    pub output: ValueId,
    #[attr(int = "i64")]
    pub dimension: Attribute<'static>,
    pub result: Vec<Type<'static>>,
}
