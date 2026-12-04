//! `InferStridedMetadataOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/InferStridedMetadataInterface.td` defines it.

/// Allows operations to participate in strided metadata analysis by providing
/// methods that allow them to specify bounds on offsets, sizes, and strides
/// of their result(s) given bounds on their input(s) if known.
///
pub trait InferStridedMetadataOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Infer the strided metadata bounds on the results of this op given
    /// the bounds on its operands.
    /// For each result value or block argument of interest, the method should
    /// call `setMetadata` with that `Value` as an argument.
    /// The `operands` parameter contains the strided metadata ranges for all the
    /// operands of the operation in order.
    /// The `getIntRange` callback is provided for obtaining the int-range
    /// analysis result for a given value.
    ///
    fn infer_strided_metadata_ranges(&self, cx: &C::Ir<'a>, op: OpId, operands: &[StridedMetadataRange], get_int_range: &dyn Fn(ValueId) -> IntegerValueRange, set_metadata: &mut dyn FnMut(ValueId, StridedMetadataRange), index_bitwidth: i32);
}

impl<C: Context> Interface for dyn InferStridedMetadataOpInterface<'static, C> {
    type Dyn<'a> = dyn InferStridedMetadataOpInterface<'a, C> + 'a;
}
