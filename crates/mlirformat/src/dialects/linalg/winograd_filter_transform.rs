use super::*;

#[mlir::op(
    "linalg.winograd_filter_transform",
    format = "attr-dict `fmr` `(` $fmr `)` `ins` `(` $filter `:` type($filter) `)` `outs` `(` $output `:` type($output) `)` `->` type($result)",
    results(result)
)]
pub struct WinogradFilterTransformOp {
    #[slot(filter_ty)]
    pub filter: ValueId,
    #[slot(output_ty)]
    pub output: ValueId,
    #[attr(int = "i32")]
    pub fmr: WinogradConv2DFmr,
    pub filter_ty: Type<'static>,
    pub output_ty: Type<'static>,
    pub result: Type<'static>,
}
