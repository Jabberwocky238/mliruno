use super::*;

#[mlir::op(
    "bufferization.clone",
    format = "$input attr-dict `:` type($input) `to` type($output)",
    traits(Reads(input), Writes(output), Allocates(output))
)]
pub struct CloneOp {
    pub input: ValueId,
    pub output: Type<'static>,
}
