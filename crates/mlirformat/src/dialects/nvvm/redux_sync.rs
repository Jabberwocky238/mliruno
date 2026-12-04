#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.redux.sync`: Redux Sync Op
///
/// `redux.sync` performs a reduction operation `kind` of the 32 bit source
/// register across all non-exited threads in the membermask.
///
/// The `abs` and `nan` attributes can be used in the case of f32 input type,
/// where the `abs` attribute causes the absolute value of the input to be used
/// in the reduction operation, and the `nan` attribute causes the reduction
/// operation to return NaN if any of the inputs to participating threads are
/// NaN.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-redux-sync)
#[mlir::op("nvvm.redux.sync", format = "$kind $val `,` $mask_and_clamp attr-dict `:` type($val) `->` type($res)", results(res), traits(NVVMRequiresSM = [800]), ods("kind" = C::DialectCases("nvvm.reduction_kind", Pick::OneOf(&["add", "and", "max", "min", "or", "umax", "umin", "xor", "fmin", "fmax"])), "abs" = C::Bool, "nan" = C::Bool), kinds(operands = [K::Any, K::Integer]))]
pub struct ReduxOp<'a> {
    #[slot(res)]
    pub val: ValueId,
    #[slot(mask_and_clamp_ty)]
    pub mask_and_clamp: ValueId,
    #[attr(dialect = "nvvm<reduction_kind")]
    pub kind: Attribute<'a>,
    #[attr(default = "false")]
    pub abs: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub nan: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub mask_and_clamp_ty: Type<'a>,
    pub res: Type<'a>,
}
