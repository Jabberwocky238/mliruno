#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.yield`: GPU yield operation
///
/// `gpu.yield` is a special terminator operation for blocks inside regions
/// in gpu ops. It returns values to the immediately enclosing gpu op.
///
/// Example:
///
/// ```mlir
/// gpu.yield %f0, %f1 : f32, f32
/// ```
#[mlir::op("gpu.yield", format = "attr-dict ($values^ `:` type($values))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, ReturnLike), effects())]
pub struct YieldOp<'a> {
    #[slot(values_ty)]
    pub values: Vec<ValueId>,
    pub values_ty: Vec<Type<'a>>,
}
