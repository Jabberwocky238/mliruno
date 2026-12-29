use super::*;

use mlircontext::Attr;

#[mlir::op(
    "memref.get_global",
    format = "$name `:` type($result) attr-dict",
    traits(Pure, FlatSymbolRefAttr(name), AnyStaticShapeMemRef(result))
)]
pub struct GetGlobalOp {
    pub name: Attr,
    pub result: Ty,
}
