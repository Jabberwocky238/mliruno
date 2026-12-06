use super::*;

#[mlir::op(
    "linalg.winograd_filter_transform",
    format = "attr-dict `fmr` `(` $fmr `)` `ins` `(` $filter `:` type($filter) `)` `outs` `(` $output `:` type($output) `)` `->` type($result)",
)]
pub struct WinogradFilterTransformOp {
    pub filter: ValueId,
    pub output: ValueId,
    #[attr(int = "i32")]
    pub fmr: WinogradConv2DFmr,
    pub result: Type<'static>,
}
