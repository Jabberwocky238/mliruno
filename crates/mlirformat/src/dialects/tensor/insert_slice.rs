#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.insert_slice`: insert_slice operation
///
/// The "insert_slice" operation insert a tensor `source` into another
/// tensor `dest` as specified by the operation's offsets, sizes and strides
/// arguments.
///
/// It returns a copy of `dest` with the proper slice updated with the value
/// of `source`.
///
/// The insert_slice operation supports the following arguments:
///
/// * source: the tensor that is inserted.
/// * dest: the tensor into which the source tensor is inserted.
/// * offsets: tensor-rank number of offsets into the `dest` tensor into which
///            the slice is inserted.
/// * sizes: tensor-rank number of sizes which specify the sizes of the source
///          tensor type.
/// * strides: tensor-rank number of strides that specify subsampling in each
///            dimension.
///
/// The representation based on offsets, sizes and strides support a
/// partially-static specification via attributes specified through the
/// `static_offsets`, `static_sizes` and `static_strides` arguments. A special
/// sentinel value ShapedType::kDynamic encodes that the corresponding entry has
/// a dynamic value.
///
/// After buffer allocation, the "insert_slice" op is expected to lower into a
/// memref.subview op.
///
/// An insert_slice operation may additionally specify insertion into a tensor
/// of higher rank than the source tensor, along dimensions that are statically
/// known to be of size 1.
/// This rank-altering behavior is not required by the op semantics: this
/// flexibility allows to progressively drop unit dimensions while lowering
/// between different flavors of ops on that operate on tensors.
/// The rank-altering behavior of tensor.insert_slice matches the rank-reducing
/// behavior of tensor.extract_slice.
///
/// #### Verification in the rank-reduced case
///
/// The same verification discussion and mechanisms apply as for ExtractSliceOp.
/// Unlike ExtractSliceOp however, there is no need for a specific inference.
///
/// Example:
///
/// ```mlir
/// // Rank-altering insert_slice.
/// %1 = tensor.insert_slice %t into %0[0, 0, 0][1, 16, 4][1, 1, 1] :
///   tensor<16x4xf32> into tensor<8x16x4xf32>
/// %3 = tensor.insert_slice %tt into %2[%o0, 4, %o2][1, %sz1, 1][1, %st1, 1] :
///   tensor<1x?xf32> into tensor<8x16x4xf32>
/// ```
#[mlir::op(
    "tensor.insert_slice",
    asm_name = "inserted_slice",
    format = "$source `into` $dest `` custom<DynamicIndexList>($offsets, $static_offsets) custom<DynamicIndexList>($sizes, $static_sizes) custom<DynamicIndexList>($strides, $static_strides) attr-dict `:` type($source) `into` type($dest)",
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
        "dest" = Tp::And(&[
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
    ),
    matches("expected result type to match dest type" = With(
        "dest",
        "result",
        Xf::Same
    ))
)]
pub struct InsertSliceOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(result)]
    pub dest: ValueId,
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


impl<'a> crate::DestinationStyleOpInterface<'a> for InsertSliceOp<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept insert_slice_accept_0 {
            input: r#"func.func @regression_insert_of_bbarg(%t0: tensor<5xf32>, %t1: tensor<10xf32>) -> tensor<10xf32> {
  %0 = tensor.insert_slice %t0 into %t1 [2] [5] [1] : tensor<5xf32> into tensor<10xf32>
  return %0 : tensor<10xf32>
}
"#,
            custom: r#"module {
  func.func @regression_insert_of_bbarg(%arg0: tensor<5xf32>, %arg1: tensor<10xf32>) -> tensor<10xf32> {
    %inserted_slice = tensor.insert_slice %arg0 into %arg1[2] [5] [1] : tensor<5xf32> into tensor<10xf32>
    return %inserted_slice : tensor<10xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<5xf32>, tensor<10xf32>) -> tensor<10xf32>, sym_name = "regression_insert_of_bbarg"}> ({
  ^bb0(%arg0: tensor<5xf32>, %arg1: tensor<10xf32>):
    %0 = "tensor.insert_slice"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>, static_offsets = array<i64: 2>, static_sizes = array<i64: 5>, static_strides = array<i64: 1>}> : (tensor<5xf32>, tensor<10xf32>) -> tensor<10xf32>
    "func.return"(%0) : (tensor<10xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_slice_accept_1 {
            input: r#"func.func @empty_insert_slice(%arg0 : tensor<0x2xi8>, %arg1 : tensor<3x3xi8>) -> tensor<3x3xi8> {
  %0 = tensor.insert_slice %arg0 into %arg1[0, 0] [0, 2] [1, 1] : tensor<0x2xi8> into tensor<3x3xi8>
  return %0 : tensor<3x3xi8>
}
"#,
            custom: r#"module {
  func.func @empty_insert_slice(%arg0: tensor<0x2xi8>, %arg1: tensor<3x3xi8>) -> tensor<3x3xi8> {
    %inserted_slice = tensor.insert_slice %arg0 into %arg1[0, 0] [0, 2] [1, 1] : tensor<0x2xi8> into tensor<3x3xi8>
    return %inserted_slice : tensor<3x3xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<0x2xi8>, tensor<3x3xi8>) -> tensor<3x3xi8>, sym_name = "empty_insert_slice"}> ({
  ^bb0(%arg0: tensor<0x2xi8>, %arg1: tensor<3x3xi8>):
    %0 = "tensor.insert_slice"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>, static_offsets = array<i64: 0, 0>, static_sizes = array<i64: 0, 2>, static_strides = array<i64: 1, 1>}> : (tensor<0x2xi8>, tensor<3x3xi8>) -> tensor<3x3xi8>
    "func.return"(%0) : (tensor<3x3xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_slice_accept_2 {
            input: r#"func.func @insert_slice_unit_dims(%arg0: tensor<1x3xf32>, %arg1: tensor<1x1xf32>) -> tensor<1x3xf32> {
  %0 = tensor.insert_slice %arg1 into %arg0[0, 2] [1, 1] [1, 1] : tensor<1x1xf32> into tensor<1x3xf32>
  return %0 : tensor<1x3xf32>
}
"#,
            custom: r#"module {
  func.func @insert_slice_unit_dims(%arg0: tensor<1x3xf32>, %arg1: tensor<1x1xf32>) -> tensor<1x3xf32> {
    %inserted_slice = tensor.insert_slice %arg1 into %arg0[0, 2] [1, 1] [1, 1] : tensor<1x1xf32> into tensor<1x3xf32>
    return %inserted_slice : tensor<1x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x3xf32>, tensor<1x1xf32>) -> tensor<1x3xf32>, sym_name = "insert_slice_unit_dims"}> ({
  ^bb0(%arg0: tensor<1x3xf32>, %arg1: tensor<1x1xf32>):
    %0 = "tensor.insert_slice"(%arg1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>, static_offsets = array<i64: 0, 2>, static_sizes = array<i64: 1, 1>, static_strides = array<i64: 1, 1>}> : (tensor<1x1xf32>, tensor<1x3xf32>) -> tensor<1x3xf32>
    "func.return"(%0) : (tensor<1x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_slice_cover_0 {
            input: r#"func.func @out_of_bounds_insert_slice(%src: tensor<5xf32>, %dst: tensor<10xf32>) -> tensor<10xf32> {
  %c10 = arith.constant 10 : index
  %r = tensor.insert_slice %src into %dst[%c10] [5] [1] : tensor<5xf32> into tensor<10xf32>
  return %r : tensor<10xf32>
}
"#,
            custom: r#"module {
  func.func @out_of_bounds_insert_slice(%arg0: tensor<5xf32>, %arg1: tensor<10xf32>) -> tensor<10xf32> {
    %c10 = arith.constant 10 : index
    %inserted_slice = tensor.insert_slice %arg0 into %arg1[%c10] [5] [1] : tensor<5xf32> into tensor<10xf32>
    return %inserted_slice : tensor<10xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<5xf32>, tensor<10xf32>) -> tensor<10xf32>, sym_name = "out_of_bounds_insert_slice"}> ({
  ^bb0(%arg0: tensor<5xf32>, %arg1: tensor<10xf32>):
    %0 = "arith.constant"() <{value = 10 : index}> : () -> index
    %1 = "tensor.insert_slice"(%arg0, %arg1, %0) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 5>, static_strides = array<i64: 1>}> : (tensor<5xf32>, tensor<10xf32>, index) -> tensor<10xf32>
    "func.return"(%1) : (tensor<10xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_slice_cover_1 {
            input: r#"func.func @out_of_bounds_insert_slice(%src: tensor<5xf32>, %dst: tensor<10xf32>, %sz: index) -> tensor<10xf32> {
  %src2 = tensor.cast %src : tensor<5xf32> to tensor<?xf32>
  %r = tensor.insert_slice %src2 into %dst[7] [%sz] [1] : tensor<?xf32> into tensor<10xf32>
  return %r : tensor<10xf32>
}
"#,
            custom: r#"module {
  func.func @out_of_bounds_insert_slice(%arg0: tensor<5xf32>, %arg1: tensor<10xf32>, %arg2: index) -> tensor<10xf32> {
    %cast = tensor.cast %arg0 : tensor<5xf32> to tensor<?xf32>
    %inserted_slice = tensor.insert_slice %cast into %arg1[7] [%arg2] [1] : tensor<?xf32> into tensor<10xf32>
    return %inserted_slice : tensor<10xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<5xf32>, tensor<10xf32>, index) -> tensor<10xf32>, sym_name = "out_of_bounds_insert_slice"}> ({
  ^bb0(%arg0: tensor<5xf32>, %arg1: tensor<10xf32>, %arg2: index):
    %0 = "tensor.cast"(%arg0) : (tensor<5xf32>) -> tensor<?xf32>
    %1 = "tensor.insert_slice"(%0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 0, 1, 0>, static_offsets = array<i64: 7>, static_sizes = array<i64: -9223372036854775808>, static_strides = array<i64: 1>}> : (tensor<?xf32>, tensor<10xf32>, index) -> tensor<10xf32>
    "func.return"(%1) : (tensor<10xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_slice_cover_2 {
            input: r#"func.func @insert_slice_to_copy(
    %I : tensor<2x3xf32>, %O : tensor<?x?xf32>,
    %off0 : index, %off1 : index,
    %sz0 : index, %sz1 : index,
    %st0 : index, %st1 : index) -> tensor<?x?xf32> {


  %0 = tensor.insert_slice %I into %O[%off0, %off1] [2, 3] [%st0, %st1]
    : tensor<2x3xf32> into tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}
"#,
            custom: r#"module {
  func.func @insert_slice_to_copy(%arg0: tensor<2x3xf32>, %arg1: tensor<?x?xf32>, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index) -> tensor<?x?xf32> {
    %inserted_slice = tensor.insert_slice %arg0 into %arg1[%arg2, %arg3] [2, 3] [%arg6, %arg7] : tensor<2x3xf32> into tensor<?x?xf32>
    return %inserted_slice : tensor<?x?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x3xf32>, tensor<?x?xf32>, index, index, index, index, index, index) -> tensor<?x?xf32>, sym_name = "insert_slice_to_copy"}> ({
  ^bb0(%arg0: tensor<2x3xf32>, %arg1: tensor<?x?xf32>, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index):
    %0 = "tensor.insert_slice"(%arg0, %arg1, %arg2, %arg3, %arg6, %arg7) <{operandSegmentSizes = array<i32: 1, 1, 2, 0, 2>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: 2, 3>, static_strides = array<i64: -9223372036854775808, -9223372036854775808>}> : (tensor<2x3xf32>, tensor<?x?xf32>, index, index, index, index) -> tensor<?x?xf32>
    "func.return"(%0) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::OffsetSizeAndStrideOpInterface<'a> for InsertSliceOp<'a> {
    fn get_offset_size_and_stride_start_operand_index<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId) -> u32 {
        2
    }

    fn get_array_attr_max_ranks<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> [u32; 3] {
        [ssa.value_type(ssa.operands(op)[1]).dims().map_or(0, |d| d.len() as u32); 3]
    }

    fn get_offsets<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        InsertSliceOp::offsets(ssa, op).to_vec()
    }

    fn get_sizes<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        InsertSliceOp::sizes(ssa, op).to_vec()
    }

    fn get_strides<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        InsertSliceOp::strides(ssa, op).to_vec()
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
