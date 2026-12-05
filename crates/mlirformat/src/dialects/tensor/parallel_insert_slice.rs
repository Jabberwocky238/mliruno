#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.parallel_insert_slice`: Specify the tensor slice update of a single thread of a parent     InParallelOpInterface op.
///
/// The `parallel_insert_slice` yields a subset tensor value to its parent
/// InParallelOpInterface. These subset tensor values are aggregated to
/// in some unspecified order into a full tensor value returned by the parent
/// parallel iterating op.
/// The `parallel_insert_slice` is one such op allowed in the
/// InParallelOpInterface op.
///
/// Conflicting writes result in undefined semantics, in that the indices written
/// to by multiple parallel updates might contain data from any of the updates,
/// or even a malformed bit pattern.
///
/// If an index is updated exactly once, the value contained at that index
/// in the resulting tensor will be equal to the value at a corresponding index
/// of a slice that was used for the updated. If an index is not updated at all,
/// its value will be equal to the one in the original tensor.
///
/// This op does not create a new value, which allows maintaining a clean
/// separation between the subset and full tensor.
///
/// Note that we cannot mark this operation as pure (Pures), even
/// though it has no side effects, because it will get DCEd during
/// canonicalization.
///
/// The parallel_insert_slice operation supports the following arguments:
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
/// After buffer allocation, the "parallel_insert_slice" op is expected to lower
/// into a memref.subview op.
///
/// A parallel_insert_slice operation may additionally specify insertion into a
/// tensor of higher rank than the source tensor, along dimensions that are
/// statically known to be of size 1.
/// This rank-altering behavior is not required by the op semantics: this
/// flexibility allows to progressively drop unit dimensions while lowering
/// between different flavors of ops on that operate on tensors.
/// The rank-altering behavior of tensor.parallel_insert_slice matches the
/// rank-reducing behavior of tensor.insert_slice and tensor.extract_slice.
///
/// #### Verification in the rank-reduced case
///
/// The same verification discussion and mechanisms apply as for ExtractSliceOp.
/// Unlike ExtractSliceOp however, there is no need for a specific inference.
#[mlir::op(
    "tensor.parallel_insert_slice",
    format = "$source `into` $dest `` custom<DynamicIndexList>($offsets, $static_offsets) custom<DynamicIndexList>($sizes, $static_sizes) custom<DynamicIndexList>($strides, $static_strides) attr-dict `:` type($source) `into` type($dest)",
    traits(AttrSizedOperandSegments),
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
        "strides" = Tp::Index
    )
)]
pub struct ParallelInsertSliceOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest_ty)]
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
    pub dest_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
    #[dtype(is = index)]
    pub sizes_ty: Type<'a>,
    #[dtype(is = index)]
    pub strides_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept parallel_insert_slice_accept_0 {
            input: r#"func.func private @callee(%i: index)

func.func @shared_outs(%arg0: tensor<1xf32>, %ub: index) -> tensor<1xf32> {
  %0 = scf.forall (%i) in (1) shared_outs(%out = %arg0) -> (tensor<1xf32>) {
    scf.forall.in_parallel {
      tensor.parallel_insert_slice %out into %out[%i] [1] [1] : tensor<1xf32> into tensor<1xf32>
    }
  }

  scf.forall (%i) in (%ub) {
    func.call @callee(%i) : (index) -> ()
  }
  return %0 : tensor<1xf32>
}
"#,
            custom: r#"module {
  func.func private @callee(index)
  func.func @shared_outs(%arg0: tensor<1xf32>, %arg1: index) -> tensor<1xf32> {
    %0 = scf.forall (%arg2) in (1) shared_outs(%arg3 = %arg0) -> (tensor<1xf32>) {
      scf.forall.in_parallel {
        tensor.parallel_insert_slice %arg3 into %arg3[%arg2] [1] [1] : tensor<1xf32> into tensor<1xf32>
      }
    }
    scf.forall (%arg2) in (%arg1) {
      func.call @callee(%arg2) : (index) -> ()
    }
    return %0 : tensor<1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "callee", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1xf32>, index) -> tensor<1xf32>, sym_name = "shared_outs"}> ({
  ^bb0(%arg0: tensor<1xf32>, %arg1: index):
    %0 = "scf.forall"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: 1>}> ({
    ^bb0(%arg3: index, %arg4: tensor<1xf32>):
      "scf.forall.in_parallel"() ({
        "tensor.parallel_insert_slice"(%arg4, %arg4, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 1>, static_strides = array<i64: 1>}> : (tensor<1xf32>, tensor<1xf32>, index) -> ()
      }) : () -> ()
    }) : (tensor<1xf32>) -> tensor<1xf32>
    "scf.forall"(%arg1) <{operandSegmentSizes = array<i32: 0, 1, 0, 0>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: -9223372036854775808>}> ({
    ^bb0(%arg2: index):
      "func.call"(%arg2) <{callee = @callee}> : (index) -> ()
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index) -> ()
    "func.return"(%0) : (tensor<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_insert_slice_accept_1 {
            input: r#"func.func @canonicalize_parallel_insert_slice_indices(
    %arg0 : tensor<1x5xf32>, %arg1: tensor<?x?xf32>, %num_threads : index) -> index
{
  %c1 = arith.constant 1 : index

  %2 = scf.forall (%tidx) in (%num_threads) shared_outs(%o = %arg1) -> (tensor<?x?xf32>) {
    scf.forall.in_parallel {
      tensor.parallel_insert_slice %arg0 into %o[%tidx, 0] [1, 5] [1, 1] : tensor<1x5xf32> into tensor<?x?xf32>
    }
  }

  %dim = tensor.dim %2, %c1 : tensor<?x?xf32>
  return %dim : index
}
"#,
            custom: r#"module {
  func.func @canonicalize_parallel_insert_slice_indices(%arg0: tensor<1x5xf32>, %arg1: tensor<?x?xf32>, %arg2: index) -> index {
    %c1 = arith.constant 1 : index
    %0 = scf.forall (%arg3) in (%arg2) shared_outs(%arg4 = %arg1) -> (tensor<?x?xf32>) {
      scf.forall.in_parallel {
        tensor.parallel_insert_slice %arg0 into %arg4[%arg3, 0] [1, 5] [1, 1] : tensor<1x5xf32> into tensor<?x?xf32>
      }
    }
    %dim = tensor.dim %0, %c1 : tensor<?x?xf32>
    return %dim : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x5xf32>, tensor<?x?xf32>, index) -> index, sym_name = "canonicalize_parallel_insert_slice_indices"}> ({
  ^bb0(%arg0: tensor<1x5xf32>, %arg1: tensor<?x?xf32>, %arg2: index):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "scf.forall"(%arg2, %arg1) <{operandSegmentSizes = array<i32: 0, 1, 0, 1>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: -9223372036854775808>}> ({
    ^bb0(%arg3: index, %arg4: tensor<?x?xf32>):
      "scf.forall.in_parallel"() ({
        "tensor.parallel_insert_slice"(%arg0, %arg4, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808, 0>, static_sizes = array<i64: 1, 5>, static_strides = array<i64: 1, 1>}> : (tensor<1x5xf32>, tensor<?x?xf32>, index) -> ()
      }) : () -> ()
    }) : (index, tensor<?x?xf32>) -> tensor<?x?xf32>
    %2 = "tensor.dim"(%1, %0) : (tensor<?x?xf32>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_insert_slice_accept_2 {
            input: r#"func.func @parallel_insert_full_slice_in_place(%2: tensor<2xf32>) -> tensor<2xf32> {
  %cst = arith.constant 0.000000e+00 : f32
  %3 = scf.forall (%arg0) in (1) shared_outs(%arg2 = %2) -> (tensor<2xf32>) {
    %fill = linalg.fill ins(%cst : f32) outs(%arg2 : tensor<2xf32>) -> tensor<2xf32>
    scf.forall.in_parallel {
      tensor.parallel_insert_slice %fill into %arg2[0] [2] [1] : tensor<2xf32> into tensor<2xf32>
    }
  } {mapping = [#gpu.thread<linear_dim_0>]}
  return %3 : tensor<2xf32>
}
"#,
            custom: r#"module {
  func.func @parallel_insert_full_slice_in_place(%arg0: tensor<2xf32>) -> tensor<2xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = scf.forall (%arg1) in (1) shared_outs(%arg2 = %arg0) -> (tensor<2xf32>) {
      %1 = linalg.fill ins(%cst : f32) outs(%arg2 : tensor<2xf32>) -> tensor<2xf32>
      scf.forall.in_parallel {
        tensor.parallel_insert_slice %1 into %arg2[0] [2] [1] : tensor<2xf32> into tensor<2xf32>
      }
    } {mapping = [#gpu.thread<linear_dim_0>]}
    return %0 : tensor<2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2xf32>) -> tensor<2xf32>, sym_name = "parallel_insert_full_slice_in_place"}> ({
  ^bb0(%arg0: tensor<2xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "scf.forall"(%arg0) <{mapping = [#gpu.thread<linear_dim_0>], operandSegmentSizes = array<i32: 0, 0, 0, 1>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: 1>}> ({
    ^bb0(%arg1: index, %arg2: tensor<2xf32>):
      %2 = "linalg.fill"(%0, %arg2) <{operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg3: f32, %arg4: f32):
        "linalg.yield"(%arg3) : (f32) -> ()
      }) : (f32, tensor<2xf32>) -> tensor<2xf32>
      "scf.forall.in_parallel"() ({
        "tensor.parallel_insert_slice"(%2, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: 2>, static_strides = array<i64: 1>}> : (tensor<2xf32>, tensor<2xf32>) -> ()
      }) : () -> ()
    }) : (tensor<2xf32>) -> tensor<2xf32>
    "func.return"(%1) : (tensor<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_insert_slice_cover_0 {
            input: r#"func.func @rank_reducing_parallel_insert_of_collapse_shape(
    %t: tensor<?x1x1x5xf32>, %d: tensor<?x?x?x?xf32>, %sz: index, %thr: index)
  -> tensor<?x?x?x?xf32> {
  %0 = tensor.collapse_shape %t [[0, 1], [2], [3]]
      : tensor<?x1x1x5xf32> into tensor<?x1x5xf32>
  %1 = scf.forall (%iv) in (%thr) shared_outs(%o = %d) -> (tensor<?x?x?x?xf32>) {
    scf.forall.in_parallel {
      tensor.parallel_insert_slice %0 into %o[0, 0, 0, 0][%sz, 1, 1, 5][1, 1, 1, 1]
          : tensor<?x1x5xf32> into tensor<?x?x?x?xf32>
    }
  }
  return %1 : tensor<?x?x?x?xf32>
}
"#,
            custom: r#"module {
  func.func @rank_reducing_parallel_insert_of_collapse_shape(%arg0: tensor<?x1x1x5xf32>, %arg1: tensor<?x?x?x?xf32>, %arg2: index, %arg3: index) -> tensor<?x?x?x?xf32> {
    %collapsed = tensor.collapse_shape %arg0 [[0, 1], [2], [3]] : tensor<?x1x1x5xf32> into tensor<?x1x5xf32>
    %0 = scf.forall (%arg4) in (%arg3) shared_outs(%arg5 = %arg1) -> (tensor<?x?x?x?xf32>) {
      scf.forall.in_parallel {
        tensor.parallel_insert_slice %collapsed into %arg5[0, 0, 0, 0] [%arg2, 1, 1, 5] [1, 1, 1, 1] : tensor<?x1x5xf32> into tensor<?x?x?x?xf32>
      }
    }
    return %0 : tensor<?x?x?x?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x1x1x5xf32>, tensor<?x?x?x?xf32>, index, index) -> tensor<?x?x?x?xf32>, sym_name = "rank_reducing_parallel_insert_of_collapse_shape"}> ({
  ^bb0(%arg0: tensor<?x1x1x5xf32>, %arg1: tensor<?x?x?x?xf32>, %arg2: index, %arg3: index):
    %0 = "tensor.collapse_shape"(%arg0) <{reassociation = [[0, 1], [2], [3]]}> : (tensor<?x1x1x5xf32>) -> tensor<?x1x5xf32>
    %1 = "scf.forall"(%arg3, %arg1) <{operandSegmentSizes = array<i32: 0, 1, 0, 1>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: -9223372036854775808>}> ({
    ^bb0(%arg4: index, %arg5: tensor<?x?x?x?xf32>):
      "scf.forall.in_parallel"() ({
        "tensor.parallel_insert_slice"(%0, %arg5, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 0, 1, 0>, static_offsets = array<i64: 0, 0, 0, 0>, static_sizes = array<i64: -9223372036854775808, 1, 1, 5>, static_strides = array<i64: 1, 1, 1, 1>}> : (tensor<?x1x5xf32>, tensor<?x?x?x?xf32>, index) -> ()
      }) : () -> ()
    }) : (index, tensor<?x?x?x?xf32>) -> tensor<?x?x?x?xf32>
    "func.return"(%1) : (tensor<?x?x?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_insert_slice_cover_1 {
            input: r#"func.func @canonicalize_parallel_insert_slice_indices(
    %arg0 : tensor<1x5xf32>, %arg1: tensor<?x?xf32>,
    %num_threads : index) -> tensor<?x?xf32>
{
  %cst = arith.constant 4.200000e+01 : f32
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index

  %2 = scf.forall (%tidx) in (%num_threads) shared_outs(%o = %arg1) -> (tensor<?x?xf32>) {
    %3 = tensor.cast %arg0 : tensor<1x5xf32> to tensor<?x5xf32>
    scf.forall.in_parallel {
      tensor.parallel_insert_slice %3 into %o[%tidx, %c0] [%c1, 5] [%c1, %c1] : tensor<?x5xf32> into tensor<?x?xf32>
    }
  }
  return %2 : tensor<?x?xf32>
}
"#,
            custom: r#"module {
  func.func @canonicalize_parallel_insert_slice_indices(%arg0: tensor<1x5xf32>, %arg1: tensor<?x?xf32>, %arg2: index) -> tensor<?x?xf32> {
    %cst = arith.constant 4.200000e+01 : f32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = scf.forall (%arg3) in (%arg2) shared_outs(%arg4 = %arg1) -> (tensor<?x?xf32>) {
      %cast = tensor.cast %arg0 : tensor<1x5xf32> to tensor<?x5xf32>
      scf.forall.in_parallel {
        tensor.parallel_insert_slice %cast into %arg4[%arg3, %c0] [%c1, 5] [%c1, %c1] : tensor<?x5xf32> into tensor<?x?xf32>
      }
    }
    return %0 : tensor<?x?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x5xf32>, tensor<?x?xf32>, index) -> tensor<?x?xf32>, sym_name = "canonicalize_parallel_insert_slice_indices"}> ({
  ^bb0(%arg0: tensor<1x5xf32>, %arg1: tensor<?x?xf32>, %arg2: index):
    %0 = "arith.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "scf.forall"(%arg2, %arg1) <{operandSegmentSizes = array<i32: 0, 1, 0, 1>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: -9223372036854775808>}> ({
    ^bb0(%arg3: index, %arg4: tensor<?x?xf32>):
      %4 = "tensor.cast"(%arg0) : (tensor<1x5xf32>) -> tensor<?x5xf32>
      "scf.forall.in_parallel"() ({
        "tensor.parallel_insert_slice"(%4, %arg4, %arg3, %1, %2, %2, %2) <{operandSegmentSizes = array<i32: 1, 1, 2, 1, 2>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: -9223372036854775808, 5>, static_strides = array<i64: -9223372036854775808, -9223372036854775808>}> : (tensor<?x5xf32>, tensor<?x?xf32>, index, index, index, index, index) -> ()
      }) : () -> ()
    }) : (index, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%3) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::OffsetSizeAndStrideOpInterface<'a> for ParallelInsertSliceOp<'a> {
    fn get_offset_size_and_stride_start_operand_index<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId) -> u32 {
        2
    }

    fn get_array_attr_max_ranks<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> [u32; 3] {
        [ssa.value_type(ssa.operands(op)[1]).dims().map_or(0, |d| d.len() as u32); 3]
    }

    fn get_offsets<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        ParallelInsertSliceOp::offsets(ssa, op).to_vec()
    }

    fn get_sizes<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        ParallelInsertSliceOp::sizes(ssa, op).to_vec()
    }

    fn get_strides<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        ParallelInsertSliceOp::strides(ssa, op).to_vec()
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
