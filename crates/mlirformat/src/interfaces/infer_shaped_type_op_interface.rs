//! `InferShapedTypeOpInterface`

use super::*;

/// Interface to infer the components of a ShapedType returned by an operation
/// that could be used during op construction, verification or shape inference.
///
/// The components consists of element type, shape and raw attribute.
///
pub trait InferShapedTypeOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Infer the components of return type of shape containter.
    ///
    /// ```text
    ///   The method takes an optional location which, if set, will be used to
    ///   report errors on. The operands and attributes correspond to those with
    ///   which an Operation would be created (e.g., as used in Operation::create)
    ///   and the regions of the op.
    ///
    ///   Unknown (e.g., unranked) shape and nullptrs for element type and attribute
    ///   may be returned by this function while returning success. E.g., partial
    ///   population of components is not error condition.
    ///
    ///   Because this method can be called from within different stages of IR
    ///   verification, implementations should not assume the arguments to
    ///   represent fully valid IR and are responsible for checking inputs for
    ///   validity to the degree necessary to perform the return type inference.
    /// ```
    fn infer_return_type_components(&self, cx: &C::Ir<'a>, op: OpId, location: Option<Option<Str<'a>>>, operands: &[ValueId], attributes: Attribute<'a>, properties: Attribute<'a>, regions: &[RegionId]) -> Result<Vec<ShapedTypeComponents<'a>>, Error>;

    /// Reify the shape computation for the operation.
    ///
    /// ```text
    ///   Insert operations using the given OpBuilder that computes the
    ///   result shape. This interface is supposed to be workable during dialect
    ///   conversion (e.g. convert from tensor world to buffer world),
    ///   where `getOperand` may be invalid. For example, some ops (e.g.
    ///   dynamic_reshape(input, target_shape)) may depend on their operands
    ///   to calculate the result shape. When the `matchAndRewrite ` method
    ///   of a conversion pattern is called, the operands of the op to convert
    ///   may have been converted into other types, which makes it invalid to
    ///   call the `getOperand` method of such op directly inside the
    ///   conversion pattern.  To solve this problem, this interface follows
    ///   the design of the conversion pattern, that is, accepting passed in
    ///   operands to avoid calling `getOperand` directly inside the interface
    ///   implementation.
    /// ```
    fn reify_return_type_shapes(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, operands: &[ValueId]) -> Result<Vec<ValueId>, Error>;
}

impl<C: Context> Interface for dyn InferShapedTypeOpInterface<'static, C> {
    type Dyn<'a> = dyn InferShapedTypeOpInterface<'a, C> + 'a;
}
