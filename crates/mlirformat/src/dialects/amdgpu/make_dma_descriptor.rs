#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.make_dma_descriptor`: Make all descriptor groups needed by TensorLoadToLDS/TensorStoreFromLDS.
///
/// Make all descriptor groups needed by tensor memory operations.
///
/// The $base operand corresponds to the base pair addresses, one must be an address in LDS
/// while the other must be a global memory location.
///
/// $global_{static/dynamic}_sizes determine the size of the tensor.
/// $global_{static/dynamic}_strides determine the strides of the tensor.
/// $shared_{static/dynamic}_sizes determines the size of the tile.
///
/// $workgroup_mask broadcast load to workgroups inside of a workgroup cluster
/// (0 = do not broadcast result to workgroup, 1 = broadcast result to workgroup). Ignored for stores.
/// An all zeros mask is interpreted as a non-broadcasted load.
///
/// $early_timeout return data to requesters as soon as cache supplies it.
///
/// Padding can be applied to the LDS address when copying from memory to LDS,
/// but not when copying from LDS to memory.
/// The values in the padded target addresses remain the same as before the operation was applied.
/// $pad_interval must be a power of two contained in [2, 256].
/// $pad_amount must be a value contained in [1, 128].
///
/// If an atomic barrier is provided, it will be arrived at **once** after
/// each load/store using this descriptor is completed.
/// Its indices must be non-negative and in-bounds for the corresponding
/// dimensions of the barrier memref.
///
/// 2D and 3D tensors may be iterated over by setting $global_increment, $lds_increment, and $iteration_count.
/// $global_increment determines how much to increment the starting global memory address per iteration in units of the $base's element type.
/// $lds_increment determines how much to increment the starting LDS address per iteration in units of the $base's element type.
/// $iterate_count determines how many times to iterate, it must be a value in the inclusive interval [1, 256].
///
/// ```mlir
///  // Example of moving a two-dimensional tensor to LDS.
///  %base = amdgpu.make_dma_base %global[0, 0], %lds[0, 0] : memref<64x64xi32>, memref<64x64xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<i32>
///  %descriptor = amdgpu.make_dma_descriptor %base globalSize [64, 64] globalStride [64, 1] sharedSize [64, 64] : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
///  amdgpu.tensor_load_to_lds %descriptor : !amdgpu.tdm_descriptor
///
///  // Example of moving a two dimension tensor to LDS where padding is applied after every integer.
///  %base = amdgpu.make_dma_base %global[0, 0], %lds[0, 0] : memref<32x32xi32>, memref<64x64xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<i32>
///  %descriptor = amdgpu.make_dma_descriptor %base globalSize [32, 32] globalStride [32, 1] sharedSize [64, 64] padShared(%pad_amount every %pad_interval) : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
///  amdgpu.tensor_load_to_lds %descriptor : !amdgpu.tdm_descriptor
/// ```
#[mlir::op("amdgpu.make_dma_descriptor", format = "$base `globalSize` custom<DynamicIndexList>($global_dynamic_sizes, $global_static_sizes) `globalStride` custom<DynamicIndexList>($global_dynamic_strides, $global_static_strides) `sharedSize` custom<DynamicIndexList>($shared_dynamic_sizes, $shared_static_sizes) ( `padShared` `(` $pad_amount^ `every` $pad_interval `)` )? ( `workgroupMask` $workgroup_mask^ ( `earlyTimeout` $early_timeout^)?)? ( `atomicBarrier` `(` $atomic_barrier_address^ `[` $atomic_barrier_indices `]` `:` type($atomic_barrier_address) `)`)? ( `iterate` $global_increment^ `,` $lds_increment `,` $iteration_count )? attr-dict `:` qualified(type($base)) `->` qualified(type($desc))", results(desc), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects(), ods("global_static_sizes" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "global_static_strides" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "shared_static_sizes" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
pub struct MakeDmaDescriptorOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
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
    #[dtype(strip = "amdgpu.tdm_base")]
    pub base_ty: Type<'a>,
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

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept make_dma_descriptor_accept_0 {
            input: r#"func.func @make_dma_descriptor(%base: !amdgpu.tdm_base<i32>) -> !amdgpu.tdm_descriptor {













  %descriptor = amdgpu.make_dma_descriptor %base globalSize [128, 64] globalStride [64, 1] sharedSize [128, 64] : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
  func.return %descriptor : !amdgpu.tdm_descriptor
}
"#,
            custom: r#"module {
  func.func @make_dma_descriptor(%arg0: !amdgpu.tdm_base<i32>) -> !amdgpu.tdm_descriptor {
    %0 = amdgpu.make_dma_descriptor %arg0 globalSize [128, 64] globalStride [64, 1] sharedSize [128, 64] : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_base<i32>) -> !amdgpu.tdm_descriptor, sym_name = "make_dma_descriptor"}> ({
  ^bb0(%arg0: !amdgpu.tdm_base<i32>):
    %0 = "amdgpu.make_dma_descriptor"(%arg0) <{global_static_sizes = array<i64: 128, 64>, global_static_strides = array<i64: 64, 1>, operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, shared_static_sizes = array<i64: 128, 64>}> : (!amdgpu.tdm_base<i32>) -> !amdgpu.tdm_descriptor
    "func.return"(%0) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept make_dma_descriptor_accept_1 {
            input: r#"func.func @test_make_dma_descriptor_no_atomic_barrier(%base: !amdgpu.tdm_base<i32>) -> !amdgpu.tdm_descriptor {

  %desc = amdgpu.make_dma_descriptor %base
    globalSize [64, 64]
    globalStride [64, 1]
    sharedSize [64, 64]
    : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
  return %desc : !amdgpu.tdm_descriptor
}
"#,
            custom: r#"module {
  func.func @test_make_dma_descriptor_no_atomic_barrier(%arg0: !amdgpu.tdm_base<i32>) -> !amdgpu.tdm_descriptor {
    %0 = amdgpu.make_dma_descriptor %arg0 globalSize [64, 64] globalStride [64, 1] sharedSize [64, 64] : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_base<i32>) -> !amdgpu.tdm_descriptor, sym_name = "test_make_dma_descriptor_no_atomic_barrier"}> ({
  ^bb0(%arg0: !amdgpu.tdm_base<i32>):
    %0 = "amdgpu.make_dma_descriptor"(%arg0) <{global_static_sizes = array<i64: 64, 64>, global_static_strides = array<i64: 64, 1>, operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, shared_static_sizes = array<i64: 64, 64>}> : (!amdgpu.tdm_base<i32>) -> !amdgpu.tdm_descriptor
    "func.return"(%0) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept make_dma_descriptor_accept_2 {
            input: r#"func.func @make_dma_descriptor(%base: !amdgpu.tdm_base<i32>) -> !amdgpu.tdm_descriptor {

























  %descriptor = amdgpu.make_dma_descriptor %base globalSize [64, 64, 64, 128, 64] globalStride [64, 64, 64, 64, 1] sharedSize [64, 64, 64, 128, 64] : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
  func.return %descriptor : !amdgpu.tdm_descriptor
}
"#,
            custom: r#"module {
  func.func @make_dma_descriptor(%arg0: !amdgpu.tdm_base<i32>) -> !amdgpu.tdm_descriptor {
    %0 = amdgpu.make_dma_descriptor %arg0 globalSize [64, 64, 64, 128, 64] globalStride [64, 64, 64, 64, 1] sharedSize [64, 64, 64, 128, 64] : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_base<i32>) -> !amdgpu.tdm_descriptor, sym_name = "make_dma_descriptor"}> ({
  ^bb0(%arg0: !amdgpu.tdm_base<i32>):
    %0 = "amdgpu.make_dma_descriptor"(%arg0) <{global_static_sizes = array<i64: 64, 64, 64, 128, 64>, global_static_strides = array<i64: 64, 64, 64, 64, 1>, operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, shared_static_sizes = array<i64: 64, 64, 64, 128, 64>}> : (!amdgpu.tdm_base<i32>) -> !amdgpu.tdm_descriptor
    "func.return"(%0) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
