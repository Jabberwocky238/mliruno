use super::*;

#[mlir::op(
    "llvm.intr.memcpy.inline",
    traits(WritesBytes(dst, len), ReadsBytes(src, len), Ordered(is_volatile), AliasScopes(alias_scopes, noalias_scopes), LLVM_AnyPointer(dst), LLVM_AnyPointer(src), I1Attr(is_volatile))
)]
pub struct MemcpyInlineOp {
    pub dst: ValueId,
    pub src: ValueId,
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
impl crate::IRParse<'_> for MemcpyInlineOp {}

impl crate::IRPrint for MemcpyInlineOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
