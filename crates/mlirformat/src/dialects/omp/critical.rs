#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.critical`: critical construct
///
/// The critical construct imposes a restriction on the associated structured
/// block (region) to be executed by only a single thread at a time.
///
/// The optional `name` argument of critical constructs is used to identify
/// them. Unnamed critical constructs behave as though an identical name was
/// specified.
#[mlir::op("omp.critical", format = "(`(` $name^ `)`)? $region attr-dict", ods("name" = C::FlatSymbolRef))]
pub struct CriticalOp<'a> {
    pub name: Option<Attribute<'a>>,
    pub region: RegionId,
}
