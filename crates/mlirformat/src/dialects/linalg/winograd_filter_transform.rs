use super::*;

#[mlir::op(
    "linalg.winograd_filter_transform",
    format = "attr-dict `fmr` `(` $fmr `)` `ins` `(` $filter `:` type($filter) `)` `outs` `(` $output `:` type($output) `)` `->` type($result)",
    traits(HasRecursiveMemoryEffects, Reads(filter), Writes(filter), Reads(output), Writes(output))
)]
pub struct WinogradFilterTransformOp {
    pub filter: ValueId,
    pub output: ValueId,
    pub fmr: WinogradConv2DFmr,
    pub result: Type<'static>,
}
