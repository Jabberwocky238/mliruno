use super::*;

#[mlir::op(
    "linalg.winograd_output_transform",
    format = "attr-dict `fmr` `(` $fmr `)` `ins` `(` $value `:` type($value) `)` `outs` `(` $output `:` type($output) `)` `->` type($result)",
    traits(HasRecursiveMemoryEffects, Reads(value), Writes(value), Reads(output), Writes(output))
)]
pub struct WinogradOutputTransformOp {
    pub value: ValueId,
    pub output: ValueId,
    pub fmr: WinogradConv2DFmr,
    pub result: Type<'static>,
}
