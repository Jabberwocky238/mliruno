use super::*;

use mlircontext::Attr;

/// MBarrier expect-tx Operation
#[mlir::op(
    "nvvm.mbarrier.expect_tx",
    format = "$addr `,` $txcount attr-dict `:` type(operands)",
    traits(AnyTypeOf<(LLVM_PointerInAddressSpace<3>, LLVM_PointerInAddressSpace<7>)>(addr), I32(txcount), MBarrierScope(addr, scope))
)]
pub struct MBarrierExpectTxOp {
    pub addr: ValueId,
    pub txcount: ValueId,
    #[attr(dialect = "nvvm.mem_scope", default = "<CTA>")]
    pub scope: Option<Attr>,
}
