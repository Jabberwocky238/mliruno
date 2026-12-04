#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Pads the operations pointed to by the target handle using the options
/// provides as operation attributes. The operation returns a handle to the
/// padded operation and to the padding operation ("tensor.pad").
///
/// To preserve tensor SSA use-def chains, the unpadded result is copied back to
/// the original destination tensor of the targeted op. The op that copies back
/// the result can be customized with `copy_back_op`:
///
/// * "bufferization.materialize_in_destination" (default)
/// * "linalg.copy"
/// * "none" (no copy back)
///
/// #### Return modes
///
/// This operation ignores non-Linalg ops and drops them in the return.
/// This operation may produce a definite failure if the padding fails for any
/// reason.
///
/// If all the operations referred to by the `target` handle pad
/// properly, the transform succeeds. Otherwise the transform produces a
/// silenceable failure.
/// The return handle points to only the subset of successfully produced
/// padded operations, which can be empty.
#[mlir::op("transform.structured.pad", format = "$target (`pad_to_multiple_of` custom<DynamicIndexList>($pad_to_multiple_of, $static_pad_to_multiple_of)^)? (`use_prescribed_tensor_shapes` $use_prescribed_tensor_shapes^)? attr-dict `:` functional-type($target $pad_to_multiple_of, $padded $pad $copy)", results(padded, pad, copy))]
pub struct PadOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(pad_to_multiple_of_ty)]
    pub pad_to_multiple_of: Vec<ValueId>,
    #[attr(default = "[]")]
    pub padding_values: Option<Attribute<'a>>,
    #[attr(default = "[]")]
    pub padding_dimensions: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_pad_to_multiple_of: Option<Attribute<'a>>,
    #[attr(default = "[]")]
    pub nofold_flags: Option<Attribute<'a>>,
    #[attr(default = "[]")]
    pub transpose_paddings: Option<Attribute<'a>>,
    #[attr(default = "\"bufferization.materialize_in_destination\"")]
    pub copy_back_op: Option<Attribute<'a>>,
    pub use_prescribed_tensor_shapes: bool,
    pub target_ty: Type<'a>,
    pub pad_to_multiple_of_ty: Vec<Type<'a>>,
    pub padded: Type<'a>,
    pub pad: Type<'a>,
    pub copy: Type<'a>,
}
