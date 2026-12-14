use super::*;

#[mlir::op(
    "linalg.winograd_input_transform",
    format = "attr-dict `fmr` `(` $fmr `)` `ins` `(` $input `:` type($input) `)` `outs` `(` $output `:` type($output) `)` `->` type($result)",
    traits(HasRecursiveMemoryEffects, Reads(input), Writes(input), Reads(output), Writes(output))
)]
pub struct WinogradInputTransformOp {
    pub input: ValueId,
    pub output: ValueId,
    pub fmr: WinogradConv2DFmr,
    pub result: Type<'static>,
}
