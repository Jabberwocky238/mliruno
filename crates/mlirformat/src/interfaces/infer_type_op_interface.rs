//! `InferTypeOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/InferTypeOpInterface.td` defines it.

/// Interface to infer the return types for an operation that could be used
/// during op construction, verification or type inference.
///
pub trait InferTypeOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Infer the return types that an op would generate.
    ///
    /// ```text
    ///   The method takes an optional location which, if set, will be used to
    ///   report errors on. The operands and attributes correspond to those with
    ///   which an Operation would be created (e.g., as used in Operation::create)
    ///   and the regions of the op. Be aware that this method is supposed to be
    ///   called with valid arguments, e.g., operands are verified, or it may result
    ///   in an undefined behavior.
    ///
    ///   The inferred result types may be less precise than what may be specified
    ///   directly or produced by refinement, but are required to be compatible
    ///   (as defined by the op's compatibility function).
    /// ```
    fn infer_return_types(&self, cx: &C::Ir<'a>, op: OpId, location: Option<Option<Str<'a>>>, operands: &[ValueId], attributes: Attribute<'a>, properties: Attribute<'a>, regions: &[RegionId]) -> Result<Vec<Type<'a>>, Error>;

    /// Refine the return types that an op would generate.
    ///
    /// ```text
    ///   This method computes the return types as `inferReturnTypes` does but
    ///   additionally takes the existing result types as input. The existing
    ///   result types can be checked as part of inference to provide more
    ///   op-specific error messages as well as part of inference to merge
    ///   additional information, attributes, during inference. It is called during
    ///   verification for ops implementing this trait with default behavior
    ///   reporting mismatch with current and inferred types printed.
    ///
    ///   The operands and attributes correspond to those with which an Operation
    ///   would be created (e.g., as used in Operation::create) and the regions of
    ///   the op. The method takes an optional location which, if set, will be used
    ///   to report errors on.
    ///
    ///   The return types may be elided or specific elements be null for elements
    ///   that should just be returned but not verified.
    ///
    ///   This method may be called from within different stages of IR verification,
    ///   implementations should not assume the arguments to represent fully valid
    ///   IR and are responsible for checking inputs for validity to the degree
    ///   necessary to perform the return type inference.
    /// ```
    fn refine_return_types(&self, cx: &C::Ir<'a>, op: OpId, location: Option<Option<Str<'a>>>, operands: &[ValueId], attributes: Attribute<'a>, properties: Attribute<'a>, regions: &[RegionId]) -> Result<Vec<Type<'a>>, Error>;

    /// Returns whether two type ranges are compatible result types.
    fn is_compatible_return_types(&self, cx: &C::Ir<'a>, op: OpId, lhs: &[Type<'a>], rhs: &[Type<'a>]) -> bool;
}

impl<C: Context> Interface for dyn InferTypeOpInterface<'static, C> {
    type Dyn<'a> = dyn InferTypeOpInterface<'a, C> + 'a;
}
