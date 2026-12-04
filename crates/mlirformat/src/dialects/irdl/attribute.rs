#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.attribute`: Define a new attribute
///
/// `irdl.attribute` defines a new attribute belonging to the `irdl.dialect`
/// parent.
///
/// The attribute parameters can be defined with an `irdl.parameters` operation
/// in the optional region.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @testd {
///   irdl.attribute @enum_attr {
///     %0 = irdl.is "foo"
///     %1 = irdl.is "bar"
///     %2 = irdl.any_of(%0, %1)
///     irdl.parameters(%2)
///   }
/// }
/// ```
///
/// The above program defines an `enum_attr` attribute inside the `testd`
/// dialect. The attribute has one `StringAttr` parameter that should be
/// either a `"foo"` or a `"bar"`.
#[mlir::op("irdl.attribute", format = "$sym_name attr-dict-with-keyword custom<SingleBlockRegion>($body)", traits(AtMostOneChildOf = [ParametersOp], HasParent = [DialectOp], IsIsolatedFromAbove, NoRegionArguments, NoTerminator), ods("sym_name" = C::Str))]
pub struct AttributeOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub body: RegionId,
}
