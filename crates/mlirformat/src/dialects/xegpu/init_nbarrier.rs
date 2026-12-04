#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.init_nbarrier`: It assigns a named barrier to the current thread.
///
/// InitNbarrierOp assigns the named barrier with the specified
/// barrier ID (0~31) to the current thread. Multiple threads may bind to the
/// same named barrier, and the `participant_thread_num` specifies the total
/// number of threads associated with the nbarrier. It returns an object of
/// NbarrierType representing the barrier
#[mlir::op("xegpu.init_nbarrier", format = "$nbarrier_id `,` $participant_thread_num attr-dict `:` type($nbarrier_id) `,` type($participant_thread_num) `->` qualified(type($result))", results(result), kinds(operands = [K::Integer, K::Integer]))]
pub struct InitNbarrierOp<'a> {
    #[slot(nbarrier_id_ty)]
    pub nbarrier_id: ValueId,
    #[slot(participant_thread_num_ty)]
    pub participant_thread_num: ValueId,
    #[dtype(is = i8)]
    pub nbarrier_id_ty: Type<'a>,
    #[dtype(is = i8)]
    pub participant_thread_num_ty: Type<'a>,
    #[dtype(is = "!xegpu.nbarrier")]
    pub result: Type<'a>,
}
