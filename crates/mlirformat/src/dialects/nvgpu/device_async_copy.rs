use super::*;

/// device-side asynchronous copy
#[mlir::op(
    "nvgpu.device_async_copy",
    format = "$src `[` $srcIndices `]` `,` $dst `[` $dstIndices `]` `,` $dstElements (`,` $srcElements^)? attr-dict `:` type($src) `to` type($dst)",
    traits(AttrSizedOperandSegments, DeviceAsyncCopy(dst, dst_indices, src, src_indices, dst_elements, bypass_l1), Writes(dst), Reads(src))
)]
pub struct DeviceAsyncCopyOp {
    pub dst: ValueId,
    #[name = "dstIndices"]
    #[dtype(is = index)]
    pub dst_indices: Vec<ValueId>,
    pub src: ValueId,
    #[name = "srcIndices"]
    #[dtype(is = index)]
    pub src_indices: Vec<ValueId>,
    #[name = "dstElements"]
    #[attr(int = "index")]
    pub dst_elements: Attribute<'static>,
    #[name = "srcElements"]
    #[dtype(is = index)]
    pub src_elements: Option<ValueId>,
    #[name = "bypassL1"]
    pub bypass_l1: bool,
    #[name = "asyncToken"]
    #[dtype(is = "!nvgpu.device.async.token")]
    pub async_token: Type<'static>,
}
