#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_users`: Get the users of a `Value`
///
/// `pdl_interp.get_users` extracts the users that accept this value. In the
/// case of a range, the union of users of the all the values are returned,
/// similarly to ResultRange::getUsers.
///
/// Example:
///
/// ```mlir
/// // Get all the users of a single value.
/// %ops = pdl_interp.get_users of %value : !pdl.value
///
/// // Get all the users of the first value in a range.
/// %ops = pdl_interp.get_users of %values : !pdl.range<value>
/// ```
#[mlir::op("pdl_interp.get_users", format = "`of` $value `:` type($value) attr-dict", results(operations), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct GetUsersOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
    #[dtype(is = "!pdl.range<operation>", strip = "pdl.range")]
    pub operations: Type<'a>,
}
