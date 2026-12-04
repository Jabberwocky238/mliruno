#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.KHR.AssumeTrue`: TBD
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// spirv.KHR.AssumeTrue %arg
/// ```
#[mlir::op("spirv.KHR.AssumeTrue", format = "$condition attr-dict", kinds(operands = [K::Bool]))]
pub struct KHRAssumeTrueOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[dtype(is = i1)]
    pub condition_ty: Type<'a>,
}
