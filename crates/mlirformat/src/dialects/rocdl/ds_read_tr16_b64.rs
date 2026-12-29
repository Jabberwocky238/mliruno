use super::*;

use crate::dialects::llvm::LlvmPtr;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.ds.read.tr16.b64",
    format = "$ptr attr-dict `:` type($ptr) `->` type($res)",
    traits(LLVM_PointerInAddressSpace<3>(ptr), LLVM_Type(res), Reads(ptr))
)]
pub struct DsReadTr16B64Op {
    #[dtype(stripped = LlvmPtr)]
    pub ptr: ValueId,
    pub alias_scopes: Option<Attr>,
    pub noalias_scopes: Option<Attr>,
    pub tbaa: Option<Attr>,
    pub res: Ty,
}
