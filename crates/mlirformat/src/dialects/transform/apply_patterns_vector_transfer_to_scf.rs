#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector transfer operations should be rewritten with scf.for
/// loops over finer-grained vector primitives.
///
/// This is usually a late step that is run after bufferization as part of the
/// process of lowering to e.g. LLVM or NVVM.
#[mlir::op("transform.apply_patterns.vector.transfer_to_scf", format = "oilist ( `max_transfer_rank` `=` $max_transfer_rank | `full_unroll` `=` $full_unroll ) attr-dict")]
pub struct ApplyTransferToScfPatternsOp<'a> {
    #[attr(int = "i64", default = "1")]
    pub max_transfer_rank: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub full_unroll: Option<Attribute<'a>>,
}
