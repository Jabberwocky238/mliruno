use super::*;

#[mlir::op(
    "llvm.intr.memset",
    traits(WritesBytes(dst, len), Ordered(is_volatile), AliasScopes(alias_scopes, noalias_scopes), LLVM_AnyPointer(dst), I8(val), AnySignlessInteger(len), I1Attr(is_volatile))
)]
pub struct MemsetOp {
    pub dst: ValueId,
    #[dtype(is = i8)]
    pub val: ValueId,
    pub len: ValueId,
    #[name = "isVolatile"]
    #[attr(int = "i1")]
    pub is_volatile: Attribute<'static>,
    pub access_groups: Option<Attribute<'static>>,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
}

// 没有 custom 形式
impl crate::IRParse<'_> for MemsetOp {}

impl crate::IRPrint for MemsetOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
