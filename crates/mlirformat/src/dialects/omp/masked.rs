#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.masked`: masked construct
///
/// Masked construct allows to specify a structured block to be executed by a subset of
/// threads of the current team.
///
/// If `filter` is specified, the masked construct masks the execution of
/// the region to only the thread id filtered. Other threads executing the
/// parallel region are not expected to execute the region specified within
/// the `masked` directive. If `filter` is not specified, master thread is
/// expected to execute the region enclosed within `masked` directive.
#[mlir::op("omp.masked", format = "oilist( `filter` `(` $filtered_thread_id `:` type($filtered_thread_id) `)` ) $region attr-dict")]
pub struct MaskedOp<'a> {
    #[slot(filtered_thread_id_ty)]
    pub filtered_thread_id: Vec<ValueId>,
    pub region: RegionId,
    pub filtered_thread_id_ty: Vec<Type<'a>>,
}
