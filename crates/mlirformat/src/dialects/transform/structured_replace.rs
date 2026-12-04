#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Replace all `target` payload ops with the single op that is contained in
/// this op's region. All targets must have zero arguments and must be isolated
/// from above.
///
/// This op is for debugging/experiments only.
///
/// #### Return modes
///
/// This operation consumes the `target` handle.
#[mlir::op("transform.structured.replace", format = "$target attr-dict-with-keyword $bodyRegion `:` custom<SemiFunctionType>(type($target), type($replacement), \"false\")", results(replacement))]
pub struct ReplaceOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
    pub target_ty: Type<'a>,
    pub replacement: Type<'a>,
}
