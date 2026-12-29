use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.memmove",
    traits(WritesBytes(dst, len), ReadsBytes(src, len), Ordered(is_volatile), AliasScopes(alias_scopes, noalias_scopes), LLVM_AnyPointer(dst), LLVM_AnyPointer(src), AnySignlessInteger(len), I1Attr(is_volatile))
)]
pub struct MemmoveOp {
    pub dst: ValueId,
    pub src: ValueId,
    pub len: ValueId,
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
impl crate::IRParse<'_> for MemmoveOp {}

impl crate::IRPrint for MemmoveOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
