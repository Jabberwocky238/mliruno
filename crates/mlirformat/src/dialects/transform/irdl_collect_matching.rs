#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.irdl.collect_matching`: Finds ops that match the IRDL definition without registering them.
#[mlir::op("transform.irdl.collect_matching", format = "`in` $root `:` functional-type($root, $matched) attr-dict-with-keyword $body", results(matched))]
pub struct IRDLCollectMatchingOp<'a> {
    #[slot(root_ty)]
    pub root: ValueId,
    pub body: RegionId,
    pub root_ty: Type<'a>,
    pub matched: Type<'a>,
}
