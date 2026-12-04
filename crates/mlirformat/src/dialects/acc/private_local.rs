#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.private_local`: Materialize privatized storage for the current parallelism context
///
/// Given a value of type `acc.private_type<T>`, materializes the underlying
/// storage (typically a `memref`) for the current thread / iteration. Which
/// slice of the privatized allocation is selected is determined by surrounding
/// parallelism assigned in the context.
///
/// The result type is usually `T` (often a `memref` that matches the logical
/// storage type). The result may instead use a different surface type that
/// still aliases the same underlying storage as `T`; in that case passes that
/// consume this operation must treat the handle type and the result type as
/// describing the same storage layout.
#[mlir::op("acc.private_local", format = "$privatized attr-dict `:` functional-type($privatized, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct PrivateLocalOp<'a> {
    #[slot(privatized_ty)]
    pub privatized: ValueId,
    #[dtype(strip = "acc.private_type")]
    pub privatized_ty: Type<'a>,
    pub output: Type<'a>,
}
