use super::*;

#[mlir::op(
    "memref.realloc",
    format = "$source (`(` $dynamicResultSize^ `)`)? attr-dict `:` type($source) `to` qualified(type($result))",
    traits(Realloc(source, dynamic_result_size, result), Frees(source), Allocates(result))
)]
pub struct ReallocOp {
    pub source: ValueId,
    #[name = "dynamicResultSize"]
    #[dtype(is = index)]
    pub dynamic_result_size: Vec<ValueId>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
