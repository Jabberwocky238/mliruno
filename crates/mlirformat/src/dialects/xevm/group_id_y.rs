#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("xevm.group_id.y", format = "(`range` $range^)? attr-dict `:` type($res)", results(res))]
pub struct WorkgroupIdYOp<'a> {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attribute<'a>>,
    pub res: Type<'a>,
}
