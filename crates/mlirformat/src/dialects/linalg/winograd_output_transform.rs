use super::*;

#[mlir::op(
    "linalg.winograd_output_transform",
    format = "attr-dict `fmr` `(` $fmr `)` `ins` `(` $value `:` type($value) `)` `outs` `(` $output `:` type($output) `)` `->` type($result)",
    results(result)
)]
pub struct WinogradOutputTransformOp {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(output_ty)]
    pub output: ValueId,
    #[attr(int = "i32")]
    pub fmr: WinogradConv2DFmr,
    pub value_ty: Type<'static>,
    pub output_ty: Type<'static>,
    pub result: Type<'static>,
}
