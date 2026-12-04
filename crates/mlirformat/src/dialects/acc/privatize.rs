#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.privatize`: Create a handle for privatized storage along parallel dimensions
///
/// Introduces a privatization handle for storage that varies across the active
/// parallel dimensions (for example OpenACC `private` / `firstprivate` after
/// recipe materialization). The handle type is `acc.private_type<T>` where
/// `T` is the logical storage type (commonly a `memref`).
///
/// Optional `index` operands supply dynamic sizes when the privatized shape
/// depends on SSA values (for example `memref<?xi32>` row lengths).
///
/// The optional `acc.par_dims` attribute records which GPU parallel dimensions
/// participate in the privatization.
#[mlir::op("acc.privatize", format = "(`(` $dynamicSizes^ `)`)? (`[` qualified($par_dims)^ `]`)? attr-dict `:` functional-type($dynamicSizes, $result)", results(result))]
pub struct PrivatizeOp<'a> {
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[attr(dialect = "acc.par_dims")]
    pub par_dims: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    #[dtype(strip = "acc.private_type")]
    pub result: Type<'a>,
}
