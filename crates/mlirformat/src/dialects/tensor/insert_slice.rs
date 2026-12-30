use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tensor.insert_slice",
    format = "$source `into` $dest `` index_list($offsets, $static_offsets) index_list($sizes, $static_sizes) index_list($strides, $static_strides) attr-dict `:` type($source) `into` type($dest)",
    traits(Pure, AllTypesMatch(dest, result), OffsetSizeStride(result, offsets, sizes, strides, static_offsets, static_sizes, static_strides), TensorInsertSlice(source, dest, static_offsets, static_sizes, static_strides))
)]
pub struct InsertSliceOp {
    pub source: ValueId,
    pub dest: ValueId,
    #[dtype(is = index)]
    pub offsets: Vec<ValueId>,
    #[dtype(is = index)]
    pub sizes: Vec<ValueId>,
    #[dtype(is = index)]
    pub strides: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_offsets: Attr,
    #[attr(dense = "i64")]
    pub static_sizes: Attr,
    #[attr(dense = "i64")]
    pub static_strides: Attr,
    pub result: Ty,
}

impl InsertSliceOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("inserted_slice".into())]);
}
