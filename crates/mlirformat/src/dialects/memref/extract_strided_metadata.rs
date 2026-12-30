use super::*;

#[mlir::op(
    "memref.extract_strided_metadata",
    format = "$source `:` type($source) `->` type($base_buffer, $offset, $sizes, $strides) attr-dict",
    traits(Pure, SameVariadicResultSize, AnyStridedMemRef(source), AnyStridedMemRefOfRank<0>(base_buffer), Index(offset, sizes, strides))
)]
pub struct ExtractStridedMetadataOp {
    pub source: ValueId,
    pub base_buffer: Ty,
    #[dtype(is = index)]
    pub offset: Ty,
    #[dtype(is = index)]
    pub sizes: Vec<Ty>,
    #[dtype(is = index)]
    pub strides: Vec<Ty>,
}

impl ExtractStridedMetadataOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `getAsmResultNames`：`%base_buffer`、`%offset`，有维度时再加 `%sizes`、`%strides`（各组第一个）
fn names(op: &ExtractStridedMetadataOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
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
