use super::*;

#[mlir::op(
    "rocdl.ds.read.tr4.b64",
    format = "$ptr attr-dict `:` type($ptr) `->` type($res)"
)]
pub struct DsReadTr4B64Op {
    #[dtype(stripped = "!llvm.ptr")]
    pub ptr: ValueId,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
