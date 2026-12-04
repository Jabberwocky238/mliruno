#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Pads the **iteration domain** of the operations pointed to by the target
/// handle using the options provided as operation attributes. Padding the
/// iteration domain induces a padding of the operands that is consistent
/// across the op semantics and, unlike for simple elementwise ops, may not be
/// trivially deducible or specifiable on operands only (e.g. convolutions).
/// Currently, only a limited set of projected permutation maps are supported.
///
/// The specification of `padding_sizes` follows that of `tile_sizes` during
/// tiling: the value "0" on a particular iterator encode "no padding". Like in
/// the case of tiling, an automatic completion by 0 to the operation rank
/// occurs.
///
/// This transformation returns a handle to the padded operation and to the
/// padding operation ("tensor.pad").
///
/// TODO: in the future this should be moved out of a specific Linalg
/// implementation file and into a more general "Structured" file.
///
/// #### Return modes
///
/// This operation ignores non-IndexingMapOpInterface ops and drops them in the
/// return. In the future, this operation will support all TilingInterfaceOps
/// for which the contract between iteration domain and operands can be
/// reified.
///
/// This operation may produce a definite failure if the padding fails for any
/// reason.
///
/// If all the operations referred to by the `target` handle pad properly, the
/// transform succeeds. Otherwise the transform produces a silenceable failure.
/// The return handle points to only the subset of successfully produced
/// padded operations, which can be empty.
#[mlir::op("transform.structured.pad_tiling_interface", format = "$target `to` (`padding_sizes` custom<DynamicIndexList>($padding_sizes, $static_padding_sizes)^)? (`pad_to_multiple_of` $pad_to_multiple_of^)? attr-dict `:` functional-type($target $padding_sizes, $padded $pad)", results(padded, pad))]
pub struct PadTilingInterfaceOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(padding_sizes_ty)]
    pub padding_sizes: Vec<ValueId>,
    #[attr(default = "[]")]
    pub padding_values: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_padding_sizes: Option<Attribute<'a>>,
    pub pad_to_multiple_of: bool,
    pub target_ty: Type<'a>,
    pub padding_sizes_ty: Vec<Type<'a>>,
    pub padded: Type<'a>,
    pub pad: Type<'a>,
}
