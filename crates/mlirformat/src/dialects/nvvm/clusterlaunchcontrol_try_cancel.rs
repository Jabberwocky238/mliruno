#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.clusterlaunchcontrol.try.cancel`: Request atomically canceling the launch of a cluster that has not started running yet
///
/// `clusterlaunchcontrol.try.cancel` requests atomically canceling the launch
/// of a cluster that has not started running yet. It asynchronously writes an
/// opaque response to shared memory indicating whether the operation succeeded
/// or failed.
///
/// Operand `smemAddress` specifies the naturally aligned address of the
/// 16-byte wide shared memory location where the request's response is written.
///
/// Operand `mbarrier` specifies the mbarrier object used to track the
/// completion of the asynchronous operation.
///
/// If `multicast` is specified, the response is asynchronously written to the
/// corresponding local shared memory location (specifed by `addr`) of each CTA
/// in the requesting cluster.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-clusterlaunchcontrol-try-cancel)
#[mlir::op("nvvm.clusterlaunchcontrol.try.cancel", format = "(`multicast` $multicast^ `,`)? $smemAddress `,` $mbarrier attr-dict", traits(NVVMRequiresSM = [1000]), ods("multicast" = C::Unit))]
pub struct ClusterLaunchControlTryCancelOp<'a> {
    #[slot(smem_address_ty, name = "smemAddress")]
    pub smem_address: ValueId,
    #[slot(mbarrier_ty)]
    pub mbarrier: ValueId,
    pub multicast: bool,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub smem_address_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub mbarrier_ty: Type<'a>,
}
