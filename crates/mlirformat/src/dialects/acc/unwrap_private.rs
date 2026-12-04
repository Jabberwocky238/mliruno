#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.unwrap_private`: Unwrap acc.private_type handle to pointer-like storage
///
/// Converts a privatization handle (`acc.private_type<T>`) to a pointer-like
/// view of the underlying private storage.
#[mlir::op("acc.unwrap_private", format = "$handle attr-dict `:` qualified(type($handle)) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct UnwrapPrivateOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[dtype(strip = "acc.private_type")]
    pub handle_ty: Type<'a>,
    pub result: Type<'a>,
}
