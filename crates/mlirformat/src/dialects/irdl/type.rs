#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.type`: Define a new type
///
/// `irdl.type` defines a new type belonging to the `irdl.dialect` parent.
///
/// The type parameters can be defined with an `irdl.parameters` operation in
/// the optional region.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @cmath {
///   irdl.type @complex {
///     %0 = irdl.is i32
///     %1 = irdl.is i64
///     %2 = irdl.any_of(%0, %1)
///     irdl.parameters(%2)
///   }
/// }
/// ```
///
/// The above program defines a type `complex` inside the dialect `cmath`. The
/// type has a single parameter that should be either `i32` or `i64`.
#[mlir::op("irdl.type", format = "$sym_name attr-dict-with-keyword custom<SingleBlockRegion>($body)", traits(AtMostOneChildOf = [ParametersOp], HasParent = [DialectOp], IsIsolatedFromAbove, NoRegionArguments, NoTerminator), ods("sym_name" = C::Str))]
pub struct TypeOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub body: RegionId,
}
