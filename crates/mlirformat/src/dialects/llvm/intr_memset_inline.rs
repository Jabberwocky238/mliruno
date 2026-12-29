use super::*;

#[mlir::op(
    "llvm.intr.memset.inline",
    traits(WritesBytes(dst, len), Ordered(is_volatile), AliasScopes(alias_scopes, noalias_scopes), LLVM_AnyPointer(dst), I8(val), I1Attr(is_volatile))
)]
pub struct MemsetInlineOp {
    pub dst: ValueId,
    #[dtype(is = i8)]
    pub val: ValueId,
    pub len: Attribute<'static>,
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
impl crate::IRParse<'_> for MemsetInlineOp {}

impl crate::IRPrint for MemsetInlineOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
