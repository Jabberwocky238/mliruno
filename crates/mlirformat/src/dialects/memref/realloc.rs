use super::*;

#[mlir::op(
    "memref.realloc",
    format = "$source (`(` $dynamicResultSize^ `)`)? attr-dict `:` type($source) `to` qualified(type($result))",
    results(result)
)]
pub struct ReallocOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dynamic_result_size_ty, name = "dynamicResultSize")]
    pub dynamic_result_size: Vec<ValueId>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub source_ty: Type<'static>,
    #[dtype(is = index)]
    pub dynamic_result_size_ty: Type<'static>,
    pub result: Type<'static>,
}
