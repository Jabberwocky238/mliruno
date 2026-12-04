//! `CastOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/CastInterfaces.td` defines it.

/// A cast-like operation is one that converts from a set of input types to a
/// set of output types. The arity of the inputs may be from 0-N, whereas the
/// arity of the outputs may be anything from 1-N. Cast-like operations are
/// trivially removable in cases where they produce an No-op, i.e when the
/// input types and output types match 1-1.
///
pub trait CastOpInterface<'a>: Op<'a> {
    /// Returns true if the given set of input and result types are compatible
    /// to cast using this cast operation.
    ///
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool;
}
