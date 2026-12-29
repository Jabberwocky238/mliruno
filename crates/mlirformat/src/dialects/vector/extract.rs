use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.extract",
    format = "$source `` index_list($dynamic_position, $static_position) attr-dict `:` type($result) `from` type($source)",
    traits(Pure, ExtractPosition(source, dynamic_position, static_position, result))
)]
pub struct ExtractOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub dynamic_position: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_position: Attr,
    pub result: Ty,
}
