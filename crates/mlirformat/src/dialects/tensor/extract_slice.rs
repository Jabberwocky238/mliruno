#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.extract_slice`: extract slice operation
///
/// The "extract_slice" operation extract a tensor from another tensor as
/// specified by the operation's offsets, sizes and strides arguments.
///
/// The extract_slice operation supports the following arguments:
///
/// * source: the "base" tensor from which to extract a slice.
/// * offsets: tensor-rank number of offsets into the "base" tensor from which
///            to extract the slice.
/// * sizes: tensor-rank number of sizes which specify the sizes of the result
///          tensor type.
/// * strides: tensor-rank number of strides specifying subsampling in each
///            dimension.
///
/// The representation based on offsets, sizes and strides support a
/// partially-static specification via attributes specified through the
/// `static_offsets`, `static_sizes` and `static_strides` arguments. A special
/// sentinel value ShapedType::kDynamic encodes that the corresponding entry has
/// a dynamic value.
///
/// After buffer allocation, the "extract_slice" op is expected to lower into a
/// memref.subview op.
///
/// An extract_slice operation may additionally reduce the rank of the resulting
/// tensor by removing dimensions that are statically known to be of size 1.
/// This rank-reduction behavior is not required by the op semantics: this
/// flexibility allows to progressively drop unit dimensions while lowering
/// between different flavors of ops on that operate on tensors.
///
/// #### Verification vs Inference in the rank-reduced case
///
/// Note that there may be multiple ways to infer a resulting rank-reduced type.
///   e.g. 1x6x1 could potentially rank-reduce to either 1x6 or 6x1 2-D shapes.
///
/// To disambiguate, the inference helpers `inferCanonicalRankReducedResultType`
/// only drop the first unit dimensions, in order:
///   e.g. 1x6x1 rank-reduced to 2-D will infer the 6x1 2-D shape, but not 1x6.
///
/// Verification however has access to result type and does not need to infer.
/// The verifier calls `isRankReducedType(getSource(), getResult())` to
/// determine whether the result type is rank-reduced from the source type.
/// This computes a so-called rank-reduction mask, consisting of dropped unit
/// dims, to map the rank-reduced type to the source type by dropping ones:
///   e.g. 1x6 is a rank-reduced version of 1x6x1 by mask {2}
///        6x1 is a rank-reduced version of 1x6x1 by mask {0}
///        1x2x1x4 is a rank-reduced version of 1x1x2x1x1x4x1 by mask {1, 4, 6}
///          (remaining common 1 dimensions are matched eagerly)
///
/// Example:
///
/// ```mlir
/// // Rank-reducing extract_slice.
/// %1 = tensor.extract_slice %0[0, 0, 0][1, 16, 4][1, 1, 1] :
///   tensor<8x16x4xf32> to tensor<16x4xf32>
/// %3 = tensor.extract_slice %2[%o0, 4, %o2][1, %sz1, 1][1, %st1, 1] :
///   tensor<8x16x4xf32> to tensor<1x?xf32>
/// ```
#[mlir::op(
    "tensor.extract_slice",
    asm_name = "extracted_slice",
    format = "$source `` custom<DynamicIndexList>($offsets, $static_offsets) custom<DynamicIndexList>($sizes, $static_sizes) custom<DynamicIndexList>($strides, $static_strides) attr-dict `:` type($source) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "static_offsets" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "static_sizes" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "static_strides" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    ),
    kinds(results = [K::Tensor]),
    types(
        "source" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "offsets" = Tp::Index,
        "sizes" = Tp::Index,
        "strides" = Tp::Index,
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ExtractSliceOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[slot(sizes_ty)]
    pub sizes: Vec<ValueId>,
    #[slot(strides_ty)]
    pub strides: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_offsets: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_sizes: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_strides: Attribute<'a>,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
    #[dtype(is = index)]
    pub sizes_ty: Type<'a>,
    #[dtype(is = index)]
    pub strides_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extract_slice_accept_0 {
            input: r#"func.func @slice_unit_dims(%arg0: tensor<1x3xf32>) -> tensor<1x1xf32> {
  %0 = tensor.extract_slice %arg0[0, 2] [1, 1] [1, 1] : tensor<1x3xf32> to tensor<1x1xf32>
  return %0 : tensor<1x1xf32>
}
"#,
            custom: r#"module {
  func.func @slice_unit_dims(%arg0: tensor<1x3xf32>) -> tensor<1x1xf32> {
    %extracted_slice = tensor.extract_slice %arg0[0, 2] [1, 1] [1, 1] : tensor<1x3xf32> to tensor<1x1xf32>
    return %extracted_slice : tensor<1x1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x3xf32>) -> tensor<1x1xf32>, sym_name = "slice_unit_dims"}> ({
  ^bb0(%arg0: tensor<1x3xf32>):
    %0 = "tensor.extract_slice"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0, 2>, static_sizes = array<i64: 1, 1>, static_strides = array<i64: 1, 1>}> : (tensor<1x3xf32>) -> tensor<1x1xf32>
    "func.return"(%0) : (tensor<1x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_slice_accept_1 {
            input: r#"func.func @out_of_bounds_extract_slice(%t: tensor<5xf32>) -> tensor<?xf32> {
  %c10 = arith.constant 10 : index
  %r = tensor.extract_slice %t[0] [%c10] [1] : tensor<5xf32> to tensor<?xf32>
  return %r : tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @out_of_bounds_extract_slice(%arg0: tensor<5xf32>) -> tensor<?xf32> {
    %c10 = arith.constant 10 : index
    %extracted_slice = tensor.extract_slice %arg0[0] [%c10] [1] : tensor<5xf32> to tensor<?xf32>
    return %extracted_slice : tensor<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<5xf32>) -> tensor<?xf32>, sym_name = "out_of_bounds_extract_slice"}> ({
  ^bb0(%arg0: tensor<5xf32>):
    %0 = "arith.constant"() <{value = 10 : index}> : () -> index
    %1 = "tensor.extract_slice"(%arg0, %0) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: -9223372036854775808>, static_strides = array<i64: 1>}> : (tensor<5xf32>, index) -> tensor<?xf32>
    "func.return"(%1) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_slice_accept_2 {
            input: r#"func.func @trivial_slice(%arg0 : tensor<4x6x16x32xi8>) -> tensor<4x6x16x32xi8> {
  %0 = tensor.extract_slice %arg0[0, 0, 0, 0] [4, 6, 16, 32] [1, 1, 1, 1] : tensor<4x6x16x32xi8> to tensor<4x6x16x32xi8>
  return %0 : tensor<4x6x16x32xi8>
}
"#,
            custom: r#"module {
  func.func @trivial_slice(%arg0: tensor<4x6x16x32xi8>) -> tensor<4x6x16x32xi8> {
    %extracted_slice = tensor.extract_slice %arg0[0, 0, 0, 0] [4, 6, 16, 32] [1, 1, 1, 1] : tensor<4x6x16x32xi8> to tensor<4x6x16x32xi8>
    return %extracted_slice : tensor<4x6x16x32xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x6x16x32xi8>) -> tensor<4x6x16x32xi8>, sym_name = "trivial_slice"}> ({
  ^bb0(%arg0: tensor<4x6x16x32xi8>):
    %0 = "tensor.extract_slice"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0, 0, 0, 0>, static_sizes = array<i64: 4, 6, 16, 32>, static_strides = array<i64: 1, 1, 1, 1>}> : (tensor<4x6x16x32xi8>) -> tensor<4x6x16x32xi8>
    "func.return"(%0) : (tensor<4x6x16x32xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_slice_cover_0 {
            input: r#"func.func @extract_slice(%tensor: tensor<1xf32>, %offset: index) {
    tensor.extract_slice %tensor[%offset] [1] [1] : tensor<1xf32> to tensor<1xf32>
    return
}
"#,
            custom: r#"module {
  func.func @extract_slice(%arg0: tensor<1xf32>, %arg1: index) {
    %extracted_slice = tensor.extract_slice %arg0[%arg1] [1] [1] : tensor<1xf32> to tensor<1xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1xf32>, index) -> (), sym_name = "extract_slice"}> ({
  ^bb0(%arg0: tensor<1xf32>, %arg1: index):
    %0 = "tensor.extract_slice"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 1>, static_strides = array<i64: 1>}> : (tensor<1xf32>, index) -> tensor<1xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_slice_cover_1 {
            input: r#"func.func @extract_slice_dynamic(%tensor: tensor<?x4xf32>, %offset: index, %size: index, %stride: index) {
    tensor.extract_slice %tensor[%offset, 0] [%size, 4] [%stride, 1] : tensor<?x4xf32> to tensor<?x4xf32>
    return
}
"#,
            custom: r#"module {
  func.func @extract_slice_dynamic(%arg0: tensor<?x4xf32>, %arg1: index, %arg2: index, %arg3: index) {
    %extracted_slice = tensor.extract_slice %arg0[%arg1, 0] [%arg2, 4] [%arg3, 1] : tensor<?x4xf32> to tensor<?x4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x4xf32>, index, index, index) -> (), sym_name = "extract_slice_dynamic"}> ({
  ^bb0(%arg0: tensor<?x4xf32>, %arg1: index, %arg2: index, %arg3: index):
    %0 = "tensor.extract_slice"(%arg0, %arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>, static_offsets = array<i64: -9223372036854775808, 0>, static_sizes = array<i64: -9223372036854775808, 4>, static_strides = array<i64: -9223372036854775808, 1>}> : (tensor<?x4xf32>, index, index, index) -> tensor<?x4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::OffsetSizeAndStrideOpInterface<'a> for ExtractSliceOp<'a> {
    fn get_offset_size_and_stride_start_operand_index<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId) -> u32 {
        1
    }

    fn get_array_attr_max_ranks<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> [u32; 3] {
        [ssa.value_type(ssa.operands(op)[0]).dims().map_or(0, |d| d.len() as u32); 3]
    }

    fn get_offsets<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        ExtractSliceOp::offsets(ssa, op).to_vec()
    }

    fn get_sizes<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        ExtractSliceOp::sizes(ssa, op).to_vec()
    }

    fn get_strides<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        ExtractSliceOp::strides(ssa, op).to_vec()
    }

    fn get_static_offsets<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId) -> Vec<i64> {
        self.static_offsets.dense_values().unwrap_or_default()
    }

    fn get_static_sizes<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId) -> Vec<i64> {
        self.static_sizes.dense_values().unwrap_or_default()
    }

    fn get_static_strides<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId) -> Vec<i64> {
        self.static_strides.dense_values().unwrap_or_default()
    }
}
