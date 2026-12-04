#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.make_gather_dma_descriptor`: Make all descriptor groups needed by TensorLoadToLDS/TensorStoreFromLDS.
///
/// Make all descriptor groups needed by tensor memory operations in gather
/// mode.
///
/// If an atomic barrier is provided, its indices must be non-negative and
/// in-bounds for the corresponding dimensions of the barrier memref.
#[mlir::op("amdgpu.make_gather_dma_descriptor", format = "$base `[` $indices `]` `globalSize` custom<DynamicIndexList>($global_dynamic_sizes, $global_static_sizes) `globalStride` custom<DynamicIndexList>($global_dynamic_strides, $global_static_strides) `sharedSize` custom<DynamicIndexList>($shared_dynamic_sizes, $shared_static_sizes) ( `padShared` `(` $pad_amount^ `every` $pad_interval `)` )? ( `workgroupMask` $workgroup_mask^ ( `earlyTimeout` $early_timeout^)?)? ( `atomicBarrier` `(` $atomic_barrier_address^ `[` $atomic_barrier_indices `]` `:` type($atomic_barrier_address) `)`)? ( `iterate` $global_increment^ `,` $lds_increment `,` $iteration_count )? attr-dict `:` qualified(type($base)) `,` type($indices) `->` qualified(type($desc))", results(desc), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects(), ods("global_static_sizes" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "global_static_strides" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "shared_static_sizes" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
pub struct MakeGatherDmaDescriptorOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(global_dynamic_sizes_ty)]
    pub global_dynamic_sizes: Vec<ValueId>,
    #[slot(global_dynamic_strides_ty)]
    pub global_dynamic_strides: Vec<ValueId>,
    #[slot(shared_dynamic_sizes_ty)]
    pub shared_dynamic_sizes: Vec<ValueId>,
    #[slot(workgroup_mask_ty)]
    pub workgroup_mask: Vec<ValueId>,
    #[slot(early_timeout_ty)]
    pub early_timeout: Vec<ValueId>,
    #[slot(pad_amount_ty)]
    pub pad_amount: Vec<ValueId>,
    #[slot(pad_interval_ty)]
    pub pad_interval: Vec<ValueId>,
    #[slot(atomic_barrier_address_ty)]
    pub atomic_barrier_address: Vec<ValueId>,
    #[slot(atomic_barrier_indices_ty)]
    pub atomic_barrier_indices: Vec<ValueId>,
    #[slot(global_increment_ty)]
    pub global_increment: Vec<ValueId>,
    #[slot(lds_increment_ty)]
    pub lds_increment: Vec<ValueId>,
    #[slot(iteration_count_ty)]
    pub iteration_count: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub global_static_sizes: Attribute<'a>,
    #[attr(dense = "i64")]
    pub global_static_strides: Attribute<'a>,
    #[attr(dense = "i64")]
    pub shared_static_sizes: Attribute<'a>,
    #[dtype(strip = "amdgpu.tdm_gather_base")]
    pub base_ty: Type<'a>,
    pub indices_ty: Type<'a>,
    #[dtype(is = index)]
    pub global_dynamic_sizes_ty: Type<'a>,
    #[dtype(is = index)]
    pub global_dynamic_strides_ty: Type<'a>,
    #[dtype(is = index)]
    pub shared_dynamic_sizes_ty: Type<'a>,
    #[dtype(is = "vector<16xi1>")]
    pub workgroup_mask_ty: Type<'a>,
    #[dtype(is = i1)]
    pub early_timeout_ty: Type<'a>,
    #[dtype(is = i32)]
    pub pad_amount_ty: Type<'a>,
    #[dtype(is = i32)]
    pub pad_interval_ty: Type<'a>,
    pub atomic_barrier_address_ty: Vec<Type<'a>>,
    #[dtype(is = index)]
    pub atomic_barrier_indices_ty: Type<'a>,
    #[dtype(is = index)]
    pub global_increment_ty: Type<'a>,
    #[dtype(is = i32)]
    pub lds_increment_ty: Type<'a>,
    #[dtype(is = index)]
    pub iteration_count_ty: Type<'a>,
    #[dtype(is = "!amdgpu.tdm_descriptor")]
    pub desc: Type<'a>,
}
