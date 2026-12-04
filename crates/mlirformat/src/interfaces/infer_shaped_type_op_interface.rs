//! `InferShapedTypeOpInterface`

use super::*;

/// Interface to infer the components of a ShapedType returned by an operation
/// that could be used during op construction, verification or shape inference.
///
/// The components consists of element type, shape and raw attribute.
///
pub trait InferShapedTypeOpInterface<'a>: Op<'a> {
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
    fn infer_return_type_components<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, location: Option<Option<Str<'a>>>, operands: &[ValueId], attributes: Attribute<'a>, properties: Attribute<'a>, regions: &[RegionId]) -> Result<Vec<ShapedTypeComponents<'a>>, Error>;
}
