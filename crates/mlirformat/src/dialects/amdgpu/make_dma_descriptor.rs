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
#[mlir::op(
    "amdgpu.make_dma_descriptor",
    format = "$base `globalSize` custom<DynamicIndexList>($global_dynamic_sizes, $global_static_sizes) `globalStride` custom<DynamicIndexList>($global_dynamic_strides, $global_static_strides) `sharedSize` custom<DynamicIndexList>($shared_dynamic_sizes, $shared_static_sizes) (`padShared` `(` $pad_amount^ `every` $pad_interval `)`)? (`workgroupMask` $workgroup_mask^ (`earlyTimeout` $early_timeout^)?)? (`atomicBarrier` `(` $atomic_barrier_address^ `[` $atomic_barrier_indices `]` `:` type($atomic_barrier_address) `)`)? (`iterate` $global_increment^ `,` $lds_increment `,` $iteration_count)? attr-dict `:` qualified(type($base)) `->` qualified(type($desc))",
    results(desc),
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "global_static_sizes" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "global_static_strides" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "shared_static_sizes" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    ),
    types(
        "base" = Tp::Dialect("amdgpu.tdm_base"),
        "global_dynamic_sizes" = Tp::Index,
        "global_dynamic_strides" = Tp::Index,
        "shared_dynamic_sizes" = Tp::Index,
        "workgroup_mask" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                16
            )
        ]),
        "early_timeout" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "pad_amount" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "pad_interval" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "atomic_barrier_address" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Dialect("amdgpu.ds_barrier_state"))
        ]),
        "atomic_barrier_indices" = Tp::Index,
        "global_increment" = Tp::Index,
        "lds_increment" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "iteration_count" = Tp::Index,
        "desc" = Tp::Dialect("amdgpu.tdm_descriptor")
    )
)]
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
        accept make_dma_descriptor_cover_0 {
            input: r#"func.func @make_dma_descriptor_iterate(%base: !amdgpu.tdm_base<i32>, %idx : index, %i32: i32) -> !amdgpu.tdm_descriptor {









  %descriptor = amdgpu.make_dma_descriptor %base globalSize [128, 64] globalStride [64, 1] sharedSize [128, 64] iterate %idx, %i32, %idx : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
  func.return %descriptor : !amdgpu.tdm_descriptor
}
"#,
            custom: r#"module {
  func.func @make_dma_descriptor_iterate(%arg0: !amdgpu.tdm_base<i32>, %arg1: index, %arg2: i32) -> !amdgpu.tdm_descriptor {
    %0 = amdgpu.make_dma_descriptor %arg0 globalSize [128, 64] globalStride [64, 1] sharedSize [128, 64] iterate %arg1, %arg2, %arg1 : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_base<i32>, index, i32) -> !amdgpu.tdm_descriptor, sym_name = "make_dma_descriptor_iterate"}> ({
  ^bb0(%arg0: !amdgpu.tdm_base<i32>, %arg1: index, %arg2: i32):
    %0 = "amdgpu.make_dma_descriptor"(%arg0, %arg1, %arg2, %arg1) <{global_static_sizes = array<i64: 128, 64>, global_static_strides = array<i64: 64, 1>, operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1>, shared_static_sizes = array<i64: 128, 64>}> : (!amdgpu.tdm_base<i32>, index, i32, index) -> !amdgpu.tdm_descriptor
    "func.return"(%0) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept make_dma_descriptor_cover_1 {
            input: r#"func.func @make_dma_descriptor_dynamic(%base: !amdgpu.tdm_base<i32>, %gs0: index, %gs1: index, %gst1: index, %shs0: index, %shs1: index) -> !amdgpu.tdm_descriptor {







  %descriptor = amdgpu.make_dma_descriptor %base globalSize [%gs1, %gs0] globalStride [%gst1, 1] sharedSize [%shs1, %shs0] : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
  func.return %descriptor : !amdgpu.tdm_descriptor
}
"#,
            custom: r#"module {
  func.func @make_dma_descriptor_dynamic(%arg0: !amdgpu.tdm_base<i32>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index) -> !amdgpu.tdm_descriptor {
    %0 = amdgpu.make_dma_descriptor %arg0 globalSize [%arg2, %arg1] globalStride [%arg3, 1] sharedSize [%arg5, %arg4] : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_base<i32>, index, index, index, index, index) -> !amdgpu.tdm_descriptor, sym_name = "make_dma_descriptor_dynamic"}> ({
  ^bb0(%arg0: !amdgpu.tdm_base<i32>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index):
    %0 = "amdgpu.make_dma_descriptor"(%arg0, %arg2, %arg1, %arg3, %arg5, %arg4) <{global_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>, global_static_strides = array<i64: -9223372036854775808, 1>, operandSegmentSizes = array<i32: 1, 2, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0>, shared_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>}> : (!amdgpu.tdm_base<i32>, index, index, index, index, index) -> !amdgpu.tdm_descriptor
    "func.return"(%0) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept make_dma_descriptor_cover_2 {
            input: r#"func.func @make_dma_descriptor_pad_enable(%base: !amdgpu.tdm_base<i32>, %pad_amount: i32, %pad_interval: i32) -> !amdgpu.tdm_descriptor {






  %descriptor = amdgpu.make_dma_descriptor %base globalSize [128, 64] globalStride [64, 1] sharedSize [128, 64] padShared(%pad_amount every %pad_interval) : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
  func.return %descriptor : !amdgpu.tdm_descriptor
}
"#,
            custom: r#"module {
  func.func @make_dma_descriptor_pad_enable(%arg0: !amdgpu.tdm_base<i32>, %arg1: i32, %arg2: i32) -> !amdgpu.tdm_descriptor {
    %0 = amdgpu.make_dma_descriptor %arg0 globalSize [128, 64] globalStride [64, 1] sharedSize [128, 64] padShared(%arg1 every %arg2) : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_base<i32>, i32, i32) -> !amdgpu.tdm_descriptor, sym_name = "make_dma_descriptor_pad_enable"}> ({
  ^bb0(%arg0: !amdgpu.tdm_base<i32>, %arg1: i32, %arg2: i32):
    %0 = "amdgpu.make_dma_descriptor"(%arg0, %arg1, %arg2) <{global_static_sizes = array<i64: 128, 64>, global_static_strides = array<i64: 64, 1>, operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0>, shared_static_sizes = array<i64: 128, 64>}> : (!amdgpu.tdm_base<i32>, i32, i32) -> !amdgpu.tdm_descriptor
    "func.return"(%0) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept make_dma_descriptor_cover_3 {
            input: r#"func.func @make_dma_descriptor_workgroup_mask(%base: !amdgpu.tdm_base<i32>, %wg_mask: vector<16xi1>, %timeout: i1) -> !amdgpu.tdm_descriptor {














  %descriptor = amdgpu.make_dma_descriptor %base globalSize [128, 64] globalStride [64, 1] sharedSize [128, 64] workgroupMask %wg_mask earlyTimeout %timeout : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
  func.return %descriptor : !amdgpu.tdm_descriptor
}
"#,
            custom: r#"module {
  func.func @make_dma_descriptor_workgroup_mask(%arg0: !amdgpu.tdm_base<i32>, %arg1: vector<16xi1>, %arg2: i1) -> !amdgpu.tdm_descriptor {
    %0 = amdgpu.make_dma_descriptor %arg0 globalSize [128, 64] globalStride [64, 1] sharedSize [128, 64] workgroupMask %arg1 earlyTimeout %arg2 : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_base<i32>, vector<16xi1>, i1) -> !amdgpu.tdm_descriptor, sym_name = "make_dma_descriptor_workgroup_mask"}> ({
  ^bb0(%arg0: !amdgpu.tdm_base<i32>, %arg1: vector<16xi1>, %arg2: i1):
    %0 = "amdgpu.make_dma_descriptor"(%arg0, %arg1, %arg2) <{global_static_sizes = array<i64: 128, 64>, global_static_strides = array<i64: 64, 1>, operandSegmentSizes = array<i32: 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0>, shared_static_sizes = array<i64: 128, 64>}> : (!amdgpu.tdm_base<i32>, vector<16xi1>, i1) -> !amdgpu.tdm_descriptor
    "func.return"(%0) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept make_dma_descriptor_cover_4 {
            input: r#"func.func @make_dma_descriptor_atomic_barrier(%base: !amdgpu.tdm_base<i32>, %barrier : memref<2x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %idx: index) -> !amdgpu.tdm_descriptor {








  %descriptor = amdgpu.make_dma_descriptor %base globalSize [128, 64]
                globalStride [64, 1]
                sharedSize [128, 64]
                atomicBarrier(%barrier[%idx] : memref<2x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>)
                : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
  func.return %descriptor : !amdgpu.tdm_descriptor
}
"#,
            custom: r#"module {
  func.func @make_dma_descriptor_atomic_barrier(%arg0: !amdgpu.tdm_base<i32>, %arg1: memref<2x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %arg2: index) -> !amdgpu.tdm_descriptor {
    %0 = amdgpu.make_dma_descriptor %arg0 globalSize [128, 64] globalStride [64, 1] sharedSize [128, 64] atomicBarrier(%arg1[%arg2] : memref<2x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_base<i32>, memref<2x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index) -> !amdgpu.tdm_descriptor, sym_name = "make_dma_descriptor_atomic_barrier"}> ({
  ^bb0(%arg0: !amdgpu.tdm_base<i32>, %arg1: memref<2x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %arg2: index):
    %0 = "amdgpu.make_dma_descriptor"(%arg0, %arg1, %arg2) <{global_static_sizes = array<i64: 128, 64>, global_static_strides = array<i64: 64, 1>, operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0>, shared_static_sizes = array<i64: 128, 64>}> : (!amdgpu.tdm_base<i32>, memref<2x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index) -> !amdgpu.tdm_descriptor
    "func.return"(%0) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
