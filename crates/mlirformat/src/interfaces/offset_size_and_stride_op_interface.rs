//! `OffsetSizeAndStrideOpInterface`

use super::*;

/// Common interface for ops that allow specifying mixed dynamic and static
/// offsets, sizes and strides variadic operands.
/// Ops that implement this interface need to expose the following methods:
///   1. `getArrayAttrMaxRanks` to specify the length of static integer
///       attributes.
///   2. `offsets`, `sizes` and `strides` variadic operands.
///   3. `static_offsets`, resp. `static_sizes` and `static_strides` integer
///       array attributes.
///   4. `getOffsetSizeAndStrideStartOperandIndex` method that specifies the
///      starting index of the OffsetSizeAndStrideOpInterface operands
///
/// The invariants of this interface are:
///   1. `static_offsets`, `static_sizes` and `static_strides` have length
///       exactly `getArrayAttrMaxRanks()`[0] (resp. [1], [2]).
///   2. `offsets`, `sizes` and `strides` have each length at most
///      `getArrayAttrMaxRanks()`[0] (resp. [1], [2]).
///   3. if an entry of `static_offsets` (resp. `static_sizes`,
///      `static_strides`) is equal to a special sentinel value, namely
///      `ShapedType::kDynamic`, then the corresponding entry is a dynamic
///      offset (resp. size, stride).
///   4. a variadic `offset` (resp. `sizes`, `strides`) operand  must be present
///      for each dynamic offset (resp. size, stride).
///   5. `offsets`, `sizes` and `strides` operands are specified in this order
///      at operand index starting at `getOffsetSizeAndStrideStartOperandIndex`.
///   6. `offsets` and `sizes` operands are non-negative.
///
/// This interface is useful to factor out common behavior and provide support
/// for carrying or injecting static behavior through the use of the static
/// attributes.
///
pub trait OffsetSizeAndStrideOpInterface<'a>: Op<'a> {
    /// Return the number of leading operands before the `offsets`, `sizes` and
    /// and `strides` operands.
    ///
    fn get_offset_size_and_stride_start_operand_index<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> u32;

    /// Return the expected rank of each of the`static_offsets`, `static_sizes`
    /// and `static_strides` attributes.
    ///
    fn get_array_attr_max_ranks<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> [u32; 3];

    /// Return the dynamic offset operands.
    ///
    fn get_offsets<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId>;

    /// Return the dynamic size operands.
    ///
    fn get_sizes<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId>;

    /// Return the dynamic stride operands.
    ///
    fn get_strides<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId>;

    /// Return the static offset attributes.
    ///
    fn get_static_offsets<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<i64>;

    /// Return the static size attributes.
    ///
    fn get_static_sizes<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<i64>;

    /// Return the dynamic stride attributes.
    ///
    fn get_static_strides<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<i64>;

    /// Return a vector of all the static or dynamic offsets of the op.
    ///
    fn get_mixed_offsets<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<Ofr>;

    /// Return a vector of all the static or dynamic sizes of the op.
    ///
    fn get_mixed_sizes<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<Ofr>;

    /// Return a vector of all the static or dynamic strides of the op.
    ///
    fn get_mixed_strides<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<Ofr>;

    /// Return true if the offset `idx` is dynamic.
    fn is_dynamic_offset<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> bool;

    /// Return true if the size `idx` is dynamic.
    fn is_dynamic_size<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> bool;

    /// Return true if the stride `idx` is dynamic.
    fn is_dynamic_stride<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> bool;

    /// Assert the offset `idx` is a static constant and return its value.
    ///
    fn get_static_offset<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> i64;

    /// Assert the size `idx` is a static constant and return its value.
    ///
    fn get_static_size<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> i64;

    /// Assert the stride `idx` is a static constant and return its value.
    ///
    fn get_static_stride<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> i64;

    /// Assert the offset `idx` is dynamic and return the position of the
    /// corresponding operand.
    ///
    fn get_index_of_dynamic_offset<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> u32;

    /// Assert the size `idx` is dynamic and return the position of the
    /// corresponding operand.
    ///
    fn get_index_of_dynamic_size<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> u32;

    /// Assert the stride `idx` is dynamic and return the position of the
    /// corresponding operand.
    ///
    fn get_index_of_dynamic_stride<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> u32;

    /// Assert the offset `idx` is dynamic and return its value.
    ///
    fn get_dynamic_offset<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> ValueId;

    /// Assert the size `idx` is dynamic and return its value.
    ///
    fn get_dynamic_size<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> ValueId;

    /// Assert the stride `idx` is dynamic and return its value.
    ///
    fn get_dynamic_stride<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> ValueId;

    /// Return true if all `other`'s offsets, sizes and strides are the same.
    /// Takes a custom `cmp` comparison function on OpFoldResult to avoid taking
    /// a dialect dependence.
    ///
    fn is_same_as<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, other: OpId, cmp: &dyn Fn(Ofr, Ofr) -> bool) -> bool;

    /// Return true if all strides are guaranteed to be 1.
    fn has_unit_stride<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool;

    /// Return true if all offsets are guaranteed to be 0.
    fn has_zero_offset<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool;
}
