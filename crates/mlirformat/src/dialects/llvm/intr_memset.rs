use super::*;

use mlircontext::Attr;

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
    pub is_volatile: Attr,
    pub access_groups: Option<Attr>,
    pub alias_scopes: Option<Attr>,
    pub noalias_scopes: Option<Attr>,
    pub tbaa: Option<Attr>,
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
}

// 没有 custom 形式
impl crate::IRParse<'_> for MemsetOp {}

impl crate::IRPrint for MemsetOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
