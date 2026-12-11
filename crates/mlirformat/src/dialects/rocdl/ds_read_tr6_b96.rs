use super::*;

#[mlir::op(
    "rocdl.ds.read.tr6.b96",
    format = "$ptr attr-dict `:` type($ptr) `->` type($res)"
)]
pub struct DsReadTr6B96Op {
    #[dtype(stripped = "!llvm.ptr")]
    pub ptr: ValueId,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
