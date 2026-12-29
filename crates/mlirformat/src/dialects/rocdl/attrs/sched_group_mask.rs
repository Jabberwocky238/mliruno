use crate::mlir;

/// 上游 `SchedGroupMask`：`#rocdl<sched_group_mask non_mem_non_sideeffect>`
#[mlir::attr(
    "rocdl.sched_group_mask",
    format = "$value",
    bits = "|"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum SchedGroupMask {
    none = 0,
    non_mem_non_sideeffect = 1,
    valu = 2,
    salu = 4,
    mfma_wmma = 8,
    all_vmem = 16,
    vmem_read = 32,
    vmem_write = 64,
    all_ds = 128,
    ds_read = 256,
    ds_write = 512,
    transcendental = 1024,
    ldsdma = 2048,
    all = 4095,
}
