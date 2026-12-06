use super::*;

#[mlir::op(
    "bufferization.clone",
    format = "$input attr-dict `:` type($input) `to` type($output)",
    results(output)
)]
pub struct CloneOp {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'static>,
    pub output: Type<'static>,
}
