use super::*;

/// Request atomically canceling the launch of a cluster that has not started running yet
#[mlir::op(
    "nvvm.clusterlaunchcontrol.try.cancel",
    format = "(`multicast` $multicast^ `,`)? $smemAddress `,` $mbarrier attr-dict",
    traits(LLVM_PointerInAddressSpace<3>(smem_address, mbarrier))
)]
pub struct ClusterLaunchControlTryCancelOp {
    pub multicast: bool,
    #[name = "smemAddress"]
    pub smem_address: ValueId,
    pub mbarrier: ValueId,
}
