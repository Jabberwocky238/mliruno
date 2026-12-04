#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("nvvm.read.ptx.sreg.clusterid.y", format = "(`range` $range^)? attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Integer]))]
pub struct ClusterIdYOp<'a> {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
