use super::*;

/// It assigns a named barrier to the current thread.
#[mlir::op(
    "xegpu.init_nbarrier",
    format = "$nbarrier_id `,` $participant_thread_num attr-dict `:` type($nbarrier_id) `,` type($participant_thread_num) `->` qualified(type($result))",
    traits(I8(nbarrier_id), I8(participant_thread_num), AnyTypeOf<XeGPU_Nbarrier>(result))
)]
pub struct InitNbarrierOp {
    pub nbarrier_id: ValueId,
    pub participant_thread_num: ValueId,
    pub result: Type<'static>,
}
