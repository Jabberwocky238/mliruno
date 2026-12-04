#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("rocdl.ds.read.tr6.b96", format = "$ptr attr-dict `:` type($ptr) `->` type($res)", results(res), effects(read(operand = 0)))]
pub struct ds_read_tr6_b96<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    pub res: Type<'a>,
}
