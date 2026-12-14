use super::*;

/// Make all descriptor groups needed by TensorLoadToLDS/TensorStoreFromLDS.
#[mlir::op(
    "amdgpu.make_gather_dma_descriptor",
    format = "$base `[` $indices `]` `globalSize` index_list($global_dynamic_sizes, $global_static_sizes) `globalStride` index_list($global_dynamic_strides, $global_static_strides) `sharedSize` index_list($shared_dynamic_sizes, $shared_static_sizes) ( `padShared` `(` $pad_amount^ `every` $pad_interval `)` )? ( `workgroupMask` $workgroup_mask^ ( `earlyTimeout` $early_timeout^)?)? ( `atomicBarrier` `(` $atomic_barrier_address^ `[` $atomic_barrier_indices `]` `:` type($atomic_barrier_address) `)`)? ( `iterate` $global_increment^ `,` $lds_increment `,` $iteration_count )? attr-dict `:` qualified(type($base)) `,` type($indices) `->` type(results)",
    traits(AnyTypeOf<AMDGPU_TDMGatherBaseType>(base), AnyTypeOf<(VectorOfMinMaxLengthAndType<1, 8, I32>, VectorOfMinMaxLengthAndType<1, 16, I16>)>(indices), Index(global_dynamic_sizes, global_dynamic_strides, shared_dynamic_sizes), FixedVectorOfLengthAndType<16, I1>(workgroup_mask), I1(early_timeout), I32(pad_amount, pad_interval), Index(atomic_barrier_indices, global_increment), I32(lds_increment), Index(iteration_count), AnyTypeOf<AMDGPU_TDMDescriptorType>(desc), AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect, GatherDmaDescriptor(base, indices, global_static_sizes), DmaDescriptor(base, global_static_sizes, global_static_strides, shared_static_sizes, workgroup_mask, early_timeout, atomic_barrier_address, atomic_barrier_indices))
)]
pub struct MakeGatherDmaDescriptorOp {
    pub base: ValueId,
    pub indices: ValueId,
    pub global_dynamic_sizes: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub global_static_sizes: Attribute<'static>,
    pub global_dynamic_strides: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub global_static_strides: Attribute<'static>,
    pub shared_dynamic_sizes: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub shared_static_sizes: Attribute<'static>,
    pub workgroup_mask: Option<ValueId>,
    pub early_timeout: Option<ValueId>,
    pub pad_amount: Option<ValueId>,
    pub pad_interval: Option<ValueId>,
    pub atomic_barrier_address: Option<ValueId>,
    pub atomic_barrier_indices: Vec<ValueId>,
    pub global_increment: Option<ValueId>,
    pub lds_increment: Option<ValueId>,
    pub iteration_count: Option<ValueId>,
    pub desc: Type<'static>,
}
