use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.memset.inline",
    traits(WritesBytes(dst, len), Ordered(is_volatile), AliasScopes(alias_scopes, noalias_scopes), LLVM_AnyPointer(dst), I8(val), I1Attr(is_volatile))
)]
pub struct MemsetInlineOp {
    pub dst: ValueId,
    #[dtype(is = i8)]
    pub val: ValueId,
    pub len: Attr,
    #[name = "isVolatile"]
    #[attr(int = "i1")]
    pub is_volatile: Attr,
    pub access_groups: Option<Attr>,
    pub alias_scopes: Option<Attr>,
    pub noalias_scopes: Option<Attr>,
    pub tbaa: Option<Attr>,
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
}

// 没有 custom 形式
impl crate::IRParse<'_> for MemsetInlineOp {}

impl crate::IRPrint for MemsetInlineOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
