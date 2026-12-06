use super::*;

#[mlir::op(
    "linalg.winograd_input_transform",
    format = "attr-dict `fmr` `(` $fmr `)` `ins` `(` $input `:` type($input) `)` `outs` `(` $output `:` type($output) `)` `->` type($result)",
    results(result)
)]
pub struct WinogradInputTransformOp {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(output_ty)]
    pub output: ValueId,
    #[attr(int = "i32")]
    pub fmr: WinogradConv2DFmr,
    pub input_ty: Type<'static>,
    pub output_ty: Type<'static>,
    pub result: Type<'static>,
}
