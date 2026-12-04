#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.regions`: Define the regions of an operation
///
/// `irdl.regions` defines the regions of an operation by accepting
/// values produced by `irdl.region` operation as arguments. Each
/// region has an identifier as name.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @example {
///   irdl.operation @op_with_regions {
///     %r1 = irdl.region with size 3
///     %0 = irdl.any
///     %r2 = irdl.region(%0)
///     irdl.regions(foo: %r1, bar: %r2)
///   }
/// }
/// ```
///
/// In the snippet above the operation is constrained to have two regions.
/// The first region (`foo`) should contain three blocks.
/// The second region (`bar`) should have one region with one argument.
#[mlir::op("irdl.regions", format = "`` custom<NamedValueList>($args, $names) attr-dict", traits(HasParent = [OperationOp]))]
pub struct RegionsOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub names: Attribute<'a>,
    #[dtype(is = "!irdl.region")]
    pub args_ty: Type<'a>,
}
