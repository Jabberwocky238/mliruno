#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.range`: Construct a range of pdl entities
///
/// `pdl.range` operations construct a range from a given set of PDL entities,
/// which all share the same underlying element type. For example, a
/// `!pdl.range<value>` may be constructed from a list of `!pdl.value`
/// or `!pdl.range<value>` entities.
///
/// Example:
///
/// ```mlir
/// // Construct a range of values.
/// %valueRange = pdl.range %inputValue, %inputRange : !pdl.value, !pdl.range<value>
///
/// // Construct a range of types.
/// %typeRange = pdl.range %inputType, %inputRange : !pdl.type, !pdl.range<type>
///
/// // Construct an empty range of types.
/// %valueRange = pdl.range : !pdl.range<type>
/// ```
///
/// TODO: Range construction is currently limited to rewrites, but it could
/// be extended to constraints under certain circustances; i.e., if we can
/// determine how to extract the underlying elements. If we can't, e.g. if
/// there are multiple sub ranges used for construction, we won't be able
/// to determine their sizes during constraint time.
#[mlir::op("pdl.range", format = "($arguments^ `:` type($arguments))? custom<RangeType>(ref(type($arguments)), type($result)) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [RewriteOp]), effects())]
pub struct RangeOp<'a> {
    #[slot(arguments_ty)]
    pub arguments: Vec<ValueId>,
    pub arguments_ty: Vec<Type<'a>>,
    #[dtype(strip = "pdl.range")]
    pub result: Type<'a>,
}
