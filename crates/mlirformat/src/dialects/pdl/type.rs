#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.type`: Define a type handle within a pattern
///
/// `pdl.type` operations capture result type constraints of `Attributes`,
/// `Values`, and `Operations`. Instances of this operation define, and
/// partially constrain, results types of a given entity. A `pdl.type` may
/// partially constrain the result by specifying a constant `Type`.
///
/// Example:
///
/// ```mlir
/// // Define a type:
/// %type = pdl.type
///
/// // Define a type with a constant value:
/// %type = pdl.type : i32
/// ```
#[mlir::op("pdl.type", format = "attr-dict (`:` $constantType^)?", results(result), ods("constantType" = C::Type(None)))]
pub struct TypeOp<'a> {
    #[attr(name = "constantType")]
    pub constant_type: Option<Attribute<'a>>,
    #[dtype(is = "!pdl.type")]
    pub result: Type<'a>,
}
