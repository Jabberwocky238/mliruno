use super::*;

#[mlir::op(
    "linalg.winograd_output_transform",
    format = "attr-dict `fmr` `(` $fmr `)` `ins` `(` $value `:` type($value) `)` `outs` `(` $output `:` type($output) `)` `->` type($result)",
)]
pub struct WinogradOutputTransformOp {
    pub value: ValueId,
    pub output: ValueId,
    #[attr(int = "i32")]
    pub fmr: WinogradConv2DFmr,
    pub result: Type<'static>,
}
