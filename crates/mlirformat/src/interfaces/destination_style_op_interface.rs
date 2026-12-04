//! `DestinationStyleOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/DestinationStyleOpInterface.td` defines it.

/// Ops that are in destination style have designated "init" operands, which act
/// as initial tensor values for the results of the operation or the init
/// buffers to which the results of the op will be written.
///
/// Init operands must be tensors or memrefs. Input operands can have any type.
/// All non-init operands are DPS inputs.
///
/// The init operands of this op are specified by the MutableOperandRange that
/// the `getDpsInitsMutable` interface methods returns. This implies that the
/// init operands must be a consecutive range of operands.
///
/// Each tensor init operand is tied to a corresponding tensor OpResult in a
/// 1-to-1 fashion. The i-th init tensor is tied to the i-th OpResult. The op
/// may not have any additional OpResults. Init operands and their tied
/// OpResults have the same type. Dynamic dimension sizes also match at runtime.
///
/// Note: This implies that a destination style op without any tensor inits must
/// not have any OpResults.
///
/// An op has "pure tensor semantics" if it has at least one tensor operand and
/// no buffer (memref) operands. It has "pure buffer semantics" if it has at
/// least one buffer (memref) operand and no tensor operands.
///
/// Destination-passing style abstraction makes certain transformations easier.
/// For example, tiling implementation can extract/insert slices from/into the
/// destination of an op and use the resulting shaped value as an iter_arg in
/// the surrounding loop structure. As another example, bufferization does not
/// have to allocate new buffers for destinations (in case of in-place
/// bufferization) and can directly reuse the existing destination buffer.
///
/// Example of a destination style op: `%r = tensor.insert_slice %t into %d`,
/// where `%t` is the single input and `%d` is the single init. `%d` is tied
/// to `%r`.
///
/// Example of an op that is not in destination style: `%r = tensor.pad %t`.
/// This op is not in destination style because `%r` and `%t` have different
/// shape.
///
pub trait DestinationStyleOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return start and end indices of the init operands range.
    fn get_dps_inits_mutable(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Operand>;
}

impl<C: Context> Interface for dyn DestinationStyleOpInterface<'static, C> {
    type Dyn<'a> = dyn DestinationStyleOpInterface<'a, C> + 'a;
}
