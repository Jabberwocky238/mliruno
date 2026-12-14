use super::*;

/// Create nd-tensor descriptor operation
#[mlir::op(
    "xegpu.create_nd_tdesc",
    format = "$source `` (`,` `shape` `:` index_list($shape, $const_shape)^ `,` `strides``:` index_list($strides, $const_strides))? attr-dict `:` type($source) `->` qualified(type($TensorDesc))",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect, TensorDescType(tensor_desc), CreateNdDesc(source, shape, strides, const_shape, const_strides, tensor_desc), DenseI64ArrayAttr(const_shape), DenseI64ArrayAttr(const_strides))
)]
pub struct CreateNdDescOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub shape: Vec<ValueId>,
    #[dtype(is = index)]
    pub strides: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_shape: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub const_strides: Option<Attribute<'static>>,
    #[name = "TensorDesc"]
    pub tensor_desc: Type<'static>,
}
