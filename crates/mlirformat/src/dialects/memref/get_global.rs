use super::*;

#[mlir::op(
    "memref.get_global",
    format = "$name `:` type($result) attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FlatSymbolRefAttr(name), AnyStaticShapeMemRef(result))
)]
pub struct GetGlobalOp {
    pub name: Attribute<'static>,
    pub result: Type<'static>,
}
