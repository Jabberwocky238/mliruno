use super::*;

#[mlir::op(
    "memref.extract_strided_metadata",
    asm_names = names,
    format = "$source `:` type($source) `->` type($base_buffer, $offset, $sizes, $strides) attr-dict",
    results(
        base_buffer,
        offset,
        sizes,
        strides
    ),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameVariadicResultSize)
)]
pub struct ExtractStridedMetadataOp {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'static>,
    pub base_buffer: Type<'static>,
    #[dtype(is = index)]
    pub offset: Type<'static>,
    #[dtype(is = index)]
    pub sizes: Vec<Type<'static>>,
    #[dtype(is = index)]
    pub strides: Vec<Type<'static>>,
}

/// MLIR 的 `getAsmResultNames`：`%base_buffer`、`%offset`，有维度时再加 `%sizes`、`%strides`（各组第一个）
fn names(op: &ExtractStridedMetadataOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    let rank = op.sizes.len();
    let mut out = vec![None; 2 + 2 * rank];
    out[0] = Some(String::from("base_buffer"));
    out[1] = Some(String::from("offset"));
    if rank > 0 {
        out[2] = Some(String::from("sizes"));
        out[2 + rank] = Some(String::from("strides"));
    }
    out
}
