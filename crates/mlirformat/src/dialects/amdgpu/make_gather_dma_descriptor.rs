#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.make_gather_dma_descriptor`: Make all descriptor groups needed by TensorLoadToLDS/TensorStoreFromLDS.
///
/// Make all descriptor groups needed by tensor memory operations in gather
/// mode.
///
/// If an atomic barrier is provided, its indices must be non-negative and
/// in-bounds for the corresponding dimensions of the barrier memref.
#[mlir::op(
    "amdgpu.make_gather_dma_descriptor",
    format = "$base `[` $indices `]` `globalSize` custom<DynamicIndexList>($global_dynamic_sizes, $global_static_sizes) `globalStride` custom<DynamicIndexList>($global_dynamic_strides, $global_static_strides) `sharedSize` custom<DynamicIndexList>($shared_dynamic_sizes, $shared_static_sizes) (`padShared` `(` $pad_amount^ `every` $pad_interval `)`)? (`workgroupMask` $workgroup_mask^ (`earlyTimeout` $early_timeout^)?)? (`atomicBarrier` `(` $atomic_barrier_address^ `[` $atomic_barrier_indices `]` `:` type($atomic_barrier_address) `)`)? (`iterate` $global_increment^ `,` $lds_increment `,` $iteration_count)? attr-dict `:` qualified(type($base)) `,` type($indices) `->` qualified(type($desc))",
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
        "base" = Tp::Dialect("amdgpu.tdm_gather_base"),
        "indices" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                )),
                Tp::NumElements(
                    Cmp::Ge,
                    1
                ),
                Tp::NumElements(
                    Cmp::Le,
                    8
                )
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Int(
                    Some(16),
                    Some(Sign::Signless)
                )),
                Tp::NumElements(
                    Cmp::Ge,
                    1
                ),
                Tp::NumElements(
                    Cmp::Le,
                    16
                )
            ])
        ]),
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

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept make_gather_dma_descriptor_accept_0 {
            input: r#"func.func @make_gather_dma_descriptor_fold(%base: !amdgpu.tdm_gather_base<i32, i32>, %idx: index, %i32: i32, %indices: vector<8xi32>) -> !amdgpu.tdm_descriptor {
  %c64 = arith.constant 64 : index

  %0 = amdgpu.make_gather_dma_descriptor %base [%indices]
        globalSize [%c64, %c64]
        globalStride [%c64, 1]
        sharedSize [%c64, %c64]
        iterate %idx, %i32, %idx
        : !amdgpu.tdm_gather_base<i32, i32>, vector<8xi32> -> !amdgpu.tdm_descriptor
  func.return %0 : !amdgpu.tdm_descriptor
}
"#,
            custom: r#"module {
  func.func @make_gather_dma_descriptor_fold(%arg0: !amdgpu.tdm_gather_base<i32, i32>, %arg1: index, %arg2: i32, %arg3: vector<8xi32>) -> !amdgpu.tdm_descriptor {
    %c64 = arith.constant 64 : index
    %0 = amdgpu.make_gather_dma_descriptor %arg0[%arg3] globalSize [%c64, %c64] globalStride [%c64, 1] sharedSize [%c64, %c64] iterate %arg1, %arg2, %arg1 : !amdgpu.tdm_gather_base<i32, i32>, vector<8xi32> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_gather_base<i32, i32>, index, i32, vector<8xi32>) -> !amdgpu.tdm_descriptor, sym_name = "make_gather_dma_descriptor_fold"}> ({
  ^bb0(%arg0: !amdgpu.tdm_gather_base<i32, i32>, %arg1: index, %arg2: i32, %arg3: vector<8xi32>):
    %0 = "arith.constant"() <{value = 64 : index}> : () -> index
    %1 = "amdgpu.make_gather_dma_descriptor"(%arg0, %arg3, %0, %0, %0, %0, %0, %arg1, %arg2, %arg1) <{global_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>, global_static_strides = array<i64: -9223372036854775808, 1>, operandSegmentSizes = array<i32: 1, 1, 2, 1, 2, 0, 0, 0, 0, 0, 0, 1, 1, 1>, shared_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>}> : (!amdgpu.tdm_gather_base<i32, i32>, vector<8xi32>, index, index, index, index, index, index, i32, index) -> !amdgpu.tdm_descriptor
    "func.return"(%1) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept make_gather_dma_descriptor_accept_1 {
            input: r#"#gpu_wg = #gpu.address_space<workgroup>

func.func @test_make_gather_dma_descriptor_atomic_barrier_expand_shape(%base: !amdgpu.tdm_gather_base<i32, i32>, %indices: vector<8xi32>, %barrier: memref<16x!amdgpu.ds_barrier_state, #gpu_wg>, %i: index, %j: index) -> !amdgpu.tdm_descriptor {

  %expand_barrier = memref.expand_shape %barrier [[0, 1]] output_shape [4, 4]
    : memref<16x!amdgpu.ds_barrier_state, #gpu_wg>
    into memref<4x4x!amdgpu.ds_barrier_state, #gpu_wg>
  %desc = amdgpu.make_gather_dma_descriptor %base[%indices]
    globalSize [64, 64]
    globalStride [64, 1]
    sharedSize [64, 64]
    atomicBarrier(%expand_barrier[%i, %j] : memref<4x4x!amdgpu.ds_barrier_state, #gpu_wg>)
    : !amdgpu.tdm_gather_base<i32, i32>, vector<8xi32> -> !amdgpu.tdm_descriptor
  return %desc : !amdgpu.tdm_descriptor
}
"#,
            custom: r#"module {
  func.func @test_make_gather_dma_descriptor_atomic_barrier_expand_shape(%arg0: !amdgpu.tdm_gather_base<i32, i32>, %arg1: vector<8xi32>, %arg2: memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %arg3: index, %arg4: index) -> !amdgpu.tdm_descriptor {
    %expand_shape = memref.expand_shape %arg2 [[0, 1]] output_shape [4, 4] : memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>> into memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
    %0 = amdgpu.make_gather_dma_descriptor %arg0[%arg1] globalSize [64, 64] globalStride [64, 1] sharedSize [64, 64] atomicBarrier(%expand_shape[%arg3, %arg4] : memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) : !amdgpu.tdm_gather_base<i32, i32>, vector<8xi32> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_gather_base<i32, i32>, vector<8xi32>, memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index, index) -> !amdgpu.tdm_descriptor, sym_name = "test_make_gather_dma_descriptor_atomic_barrier_expand_shape"}> ({
  ^bb0(%arg0: !amdgpu.tdm_gather_base<i32, i32>, %arg1: vector<8xi32>, %arg2: memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %arg3: index, %arg4: index):
    %0 = "memref.expand_shape"(%arg2) <{reassociation = [[0, 1]], static_output_shape = array<i64: 4, 4>}> : (memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) -> memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
    %1 = "amdgpu.make_gather_dma_descriptor"(%arg0, %arg1, %0, %arg3, %arg4) <{global_static_sizes = array<i64: 64, 64>, global_static_strides = array<i64: 64, 1>, operandSegmentSizes = array<i32: 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 0, 0>, shared_static_sizes = array<i64: 64, 64>}> : (!amdgpu.tdm_gather_base<i32, i32>, vector<8xi32>, memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index, index) -> !amdgpu.tdm_descriptor
    "func.return"(%1) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept make_gather_dma_descriptor_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_gather_base<i32, i32>, index, i32, vector<8xi32>) -> !amdgpu.tdm_descriptor, sym_name = "make_gather_dma_descriptor_fold"}> ({
  ^bb0(%arg0: !amdgpu.tdm_gather_base<i32, i32>, %arg1: index, %arg2: i32, %arg3: vector<8xi32>):
    %0 = "arith.constant"() <{value = 64 : index}> : () -> index
    %1 = "amdgpu.make_gather_dma_descriptor"(%arg0, %arg3, %0, %0, %0, %0, %0, %arg2, %arg1, %arg2, %arg1) <{global_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>, global_static_strides = array<i64: -9223372036854775808, 1>, operandSegmentSizes = array<i32: 1, 1, 2, 1, 2, 0, 0, 1, 0, 0, 0, 1, 1, 1>, shared_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>}> : (!amdgpu.tdm_gather_base<i32, i32>, vector<8xi32>, index, index, index, index, index, i32, index, i32, index) -> !amdgpu.tdm_descriptor
    "func.return"(%1) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @make_gather_dma_descriptor_fold(%arg0: !amdgpu.tdm_gather_base<i32, i32>, %arg1: index, %arg2: i32, %arg3: vector<8xi32>) -> !amdgpu.tdm_descriptor {
    %c64 = arith.constant 64 : index
    %0 = amdgpu.make_gather_dma_descriptor %arg0[%arg3] globalSize [%c64, %c64] globalStride [%c64, 1] sharedSize [%c64, %c64] padShared(%arg2 every ) iterate %arg1, %arg2, %arg1 : !amdgpu.tdm_gather_base<i32, i32>, vector<8xi32> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_gather_base<i32, i32>, index, i32, vector<8xi32>) -> !amdgpu.tdm_descriptor, sym_name = "make_gather_dma_descriptor_fold"}> ({
  ^bb0(%arg0: !amdgpu.tdm_gather_base<i32, i32>, %arg1: index, %arg2: i32, %arg3: vector<8xi32>):
    %0 = "arith.constant"() <{value = 64 : index}> : () -> index
    %1 = "amdgpu.make_gather_dma_descriptor"(%arg0, %arg3, %0, %0, %0, %0, %0, %arg2, %arg1, %arg2, %arg1) <{global_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>, global_static_strides = array<i64: -9223372036854775808, 1>, operandSegmentSizes = array<i32: 1, 1, 2, 1, 2, 0, 0, 1, 0, 0, 0, 1, 1, 1>, shared_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>}> : (!amdgpu.tdm_gather_base<i32, i32>, vector<8xi32>, index, index, index, index, index, i32, index, i32, index) -> !amdgpu.tdm_descriptor
    "func.return"(%1) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept make_gather_dma_descriptor_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_gather_base<i32, i32>, index, i32, vector<8xi32>) -> !amdgpu.tdm_descriptor, sym_name = "make_gather_dma_descriptor_fold"}> ({
  ^bb0(%arg0: !amdgpu.tdm_gather_base<i32, i32>, %arg1: index, %arg2: i32, %arg3: vector<8xi32>):
    %0 = "arith.constant"() <{value = 64 : index}> : () -> index
    %1 = "amdgpu.make_gather_dma_descriptor"(%arg0, %arg3, %0, %0, %0, %0, %0, %arg2, %arg1, %arg2, %arg1) <{global_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>, global_static_strides = array<i64: -9223372036854775808, 1>, operandSegmentSizes = array<i32: 1, 1, 2, 1, 2, 0, 0, 0, 1, 0, 0, 1, 1, 1>, shared_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>}> : (!amdgpu.tdm_gather_base<i32, i32>, vector<8xi32>, index, index, index, index, index, i32, index, i32, index) -> !amdgpu.tdm_descriptor
    "func.return"(%1) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @make_gather_dma_descriptor_fold(%arg0: !amdgpu.tdm_gather_base<i32, i32>, %arg1: index, %arg2: i32, %arg3: vector<8xi32>) -> !amdgpu.tdm_descriptor {
    %c64 = arith.constant 64 : index
    %0 = amdgpu.make_gather_dma_descriptor %arg0[%arg3] globalSize [%c64, %c64] globalStride [%c64, 1] sharedSize [%c64, %c64] iterate %arg1, %arg2, %arg1 : !amdgpu.tdm_gather_base<i32, i32>, vector<8xi32> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_gather_base<i32, i32>, index, i32, vector<8xi32>) -> !amdgpu.tdm_descriptor, sym_name = "make_gather_dma_descriptor_fold"}> ({
  ^bb0(%arg0: !amdgpu.tdm_gather_base<i32, i32>, %arg1: index, %arg2: i32, %arg3: vector<8xi32>):
    %0 = "arith.constant"() <{value = 64 : index}> : () -> index
    %1 = "amdgpu.make_gather_dma_descriptor"(%arg0, %arg3, %0, %0, %0, %0, %0, %arg2, %arg1, %arg2, %arg1) <{global_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>, global_static_strides = array<i64: -9223372036854775808, 1>, operandSegmentSizes = array<i32: 1, 1, 2, 1, 2, 0, 0, 0, 1, 0, 0, 1, 1, 1>, shared_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>}> : (!amdgpu.tdm_gather_base<i32, i32>, vector<8xi32>, index, index, index, index, index, i32, index, i32, index) -> !amdgpu.tdm_descriptor
    "func.return"(%1) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify make_gather_dma_descriptor_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_gather_base<i32, i32>, index, i32, vector<8xi32>) -> !amdgpu.tdm_descriptor, sym_name = "make_gather_dma_descriptor_fold"}> ({
  ^bb0(%arg0: !amdgpu.tdm_gather_base<i32, i32>, %arg1: index, %arg2: i32, %arg3: vector<8xi32>):
    %0 = "arith.constant"() <{value = 64 : index}> : () -> index
    %1 = "amdgpu.make_gather_dma_descriptor"(%arg0, %arg3, %0, %0, %0, %0, %0, %arg0, %arg1, %arg2, %arg1) <{global_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>, global_static_strides = array<i64: -9223372036854775808, 1>, operandSegmentSizes = array<i32: 1, 1, 2, 1, 2, 0, 1, 0, 0, 0, 0, 1, 1, 1>, shared_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>}> : (!amdgpu.tdm_gather_base<i32, i32>, vector<8xi32>, index, index, index, index, index, !amdgpu.tdm_gather_base<i32, i32>, index, i32, index) -> !amdgpu.tdm_descriptor
    "func.return"(%1) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'amdgpu.make_gather_dma_descriptor' op operand #7 must be 1-bit signless integer, but got '!amdgpu.tdm_gather_base<i32, i32>'"#,
        }
        reject_verify make_gather_dma_descriptor_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_gather_base<i32, i32>, index, i32, vector<8xi32>) -> !amdgpu.tdm_descriptor, sym_name = "make_gather_dma_descriptor_fold"}> ({
  ^bb0(%arg0: !amdgpu.tdm_gather_base<i32, i32>, %arg1: index, %arg2: i32, %arg3: vector<8xi32>):
    %0 = "arith.constant"() <{value = 64 : index}> : () -> index
    %1 = "amdgpu.make_gather_dma_descriptor"(%arg0, %arg3, %0, %0, %0, %0, %0, %arg0, %arg1, %arg2, %arg1) <{global_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>, global_static_strides = array<i64: -9223372036854775808, 1>, operandSegmentSizes = array<i32: 1, 1, 2, 1, 2, 1, 0, 0, 0, 0, 0, 1, 1, 1>, shared_static_sizes = array<i64: -9223372036854775808, -9223372036854775808>}> : (!amdgpu.tdm_gather_base<i32, i32>, vector<8xi32>, index, index, index, index, index, !amdgpu.tdm_gather_base<i32, i32>, index, i32, index) -> !amdgpu.tdm_descriptor
    "func.return"(%1) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'amdgpu.make_gather_dma_descriptor' op operand #7 must be fixed-length vector of 1-bit signless integer values of length 16, but got '!amdgpu.tdm_gather_base<i32, i32>'"#,
        }
    }
}
