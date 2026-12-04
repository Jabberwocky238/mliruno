#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector transpose-like operations should be lowered to
/// finer-grained vector primitives.
///
/// This is usually a late step that is run after bufferization as part of the
/// process of lowering to e.g. LLVM or NVVM.
#[mlir::op("transform.apply_patterns.vector.lower_transpose", format = "oilist ( `lowering_strategy` `=` $lowering_strategy | `avx2_lowering_strategy` `=` $avx2_lowering_strategy ) attr-dict")]
pub struct ApplyLowerTransposePatternsOp<'a> {
    #[attr(int = "i32", default = "0")]
    pub lowering_strategy: Option<VectorTransposeLowering>,
    #[attr(default = "false")]
    pub avx2_lowering_strategy: Option<Attribute<'a>>,
}
