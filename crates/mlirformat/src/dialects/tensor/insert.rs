#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.insert`: element insertion operation
///
/// The `tensor.insert` op inserts a scalar into a ranked tensor `dest` as
/// specified by the operation's indices.
///
/// It returns a copy of `dest` with the indexed position updated to the value
/// of `scalar`.
///
/// The arity of `indices `must match the rank of the tensor `dest`. All
/// indices should be of `index` type.
///
/// Example:
///
/// ```mlir
/// %4 = tensor.insert %t into %dest[%1, %2] : tensor<4x4xi32>
/// %5 = tensor.insert %rt into %dest[%1, %2] : tensor<?x?xi32>
/// ```
#[mlir::op(
    "tensor.insert",
    asm_name = "inserted",
    format = "$scalar `into` $dest `[` $indices `]` attr-dict `:` type($dest)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Tensor]),
    types(
        "scalar" = Tp::Not(&Tp::Token),
        "dest" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index,
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches(
        "result type matches type of dest" = With(
            "dest",
            "result",
            Xf::Same
        ),
        "scalar type matches element type of dest" = With(
            "dest",
            "scalar",
            Xf::Elem
        )
    )
)]
pub struct InsertOp<'a> {
    #[slot(scalar_ty)]
    pub scalar: ValueId,
    #[slot(result)]
    pub dest: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[dtype(el = result)]
    pub scalar_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub result: Type<'a>,
}


impl<'a> crate::DestinationStyleOpInterface<'a> for InsertOp<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept insert_accept_0 {
            input: r#"func.func @insert(%arg0: f32, %arg1: index, %arg2: tensor<?x?x?xf32>) {
  %0 = tensor.insert %arg0 into %arg2[%arg1, %arg1, %arg1] : tensor<?x?x?xf32>
  return
}
"#,
            custom: r#"module {
  func.func @insert(%arg0: f32, %arg1: index, %arg2: tensor<?x?x?xf32>) {
    %inserted = tensor.insert %arg0 into %arg2[%arg1, %arg1, %arg1] : tensor<?x?x?xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, index, tensor<?x?x?xf32>) -> (), sym_name = "insert"}> ({
  ^bb0(%arg0: f32, %arg1: index, %arg2: tensor<?x?x?xf32>):
    %0 = "tensor.insert"(%arg0, %arg2, %arg1, %arg1, %arg1) : (f32, tensor<?x?x?xf32>, index, index, index) -> tensor<?x?x?xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_accept_1 {
            input: r#"func.func @tensor.insert(%t1: tensor<5xf32>, %idx1: index, %f: f32) -> tensor<5xf32> {
  %0 = tensor.insert %f into %t1[%idx1] : tensor<5xf32>

  return %0 : tensor<5xf32>
}
"#,
            custom: r#"module {
  func.func @tensor.insert(%arg0: tensor<5xf32>, %arg1: index, %arg2: f32) -> tensor<5xf32> {
    %inserted = tensor.insert %arg2 into %arg0[%arg1] : tensor<5xf32>
    return %inserted : tensor<5xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<5xf32>, index, f32) -> tensor<5xf32>, sym_name = "tensor.insert"}> ({
  ^bb0(%arg0: tensor<5xf32>, %arg1: index, %arg2: f32):
    %0 = "tensor.insert"(%arg2, %arg0, %arg1) : (f32, tensor<5xf32>, index) -> tensor<5xf32>
    "func.return"(%0) : (tensor<5xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_accept_2 {
            input: r#"func.func @simple_tensor_test(%t1 : tensor<?xf32>, %f : f32) -> tensor<?xf32> {
  %c0 = arith.constant 0 : index
  %0 = tensor.insert %f into %t1[%c0] : tensor<?xf32>
  return %0 : tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @simple_tensor_test(%arg0: tensor<?xf32>, %arg1: f32) -> tensor<?xf32> {
    %c0 = arith.constant 0 : index
    %inserted = tensor.insert %arg1 into %arg0[%c0] : tensor<?xf32>
    return %inserted : tensor<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf32>, f32) -> tensor<?xf32>, sym_name = "simple_tensor_test"}> ({
  ^bb0(%arg0: tensor<?xf32>, %arg1: f32):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "tensor.insert"(%arg1, %arg0, %0) : (f32, tensor<?xf32>, index) -> tensor<?xf32>
    "func.return"(%1) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_cover_0 {
            input: r#"func.func @write_to_alloc_tensor_or_readonly_tensor(%arg0: tensor<i32>,
                                                    %cond: i1, %val: i32)
  -> tensor<i32>
{
  %3 = scf.if %cond -> (tensor<i32>) {
    scf.yield %arg0 : tensor<i32>
  } else {
    %7 = bufferization.alloc_tensor() : tensor<i32>
    %8 = tensor.insert %val into %7[] : tensor<i32>
    scf.yield %8 : tensor<i32>
  }
  return %3 : tensor<i32>
}
"#,
            custom: r#"module {
  func.func @write_to_alloc_tensor_or_readonly_tensor(%arg0: tensor<i32>, %arg1: i1, %arg2: i32) -> tensor<i32> {
    %0 = scf.if %arg1 -> (tensor<i32>) {
      scf.yield %arg0 : tensor<i32>
    } else {
      %1 = bufferization.alloc_tensor() : tensor<i32>
      %inserted = tensor.insert %arg2 into %1[] : tensor<i32>
      scf.yield %inserted : tensor<i32>
    }
    return %0 : tensor<i32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<i32>, i1, i32) -> tensor<i32>, sym_name = "write_to_alloc_tensor_or_readonly_tensor"}> ({
  ^bb0(%arg0: tensor<i32>, %arg1: i1, %arg2: i32):
    %0 = "scf.if"(%arg1) ({
      "scf.yield"(%arg0) : (tensor<i32>) -> ()
    }, {
      %1 = "bufferization.alloc_tensor"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> tensor<i32>
      %2 = "tensor.insert"(%arg2, %1) : (i32, tensor<i32>) -> tensor<i32>
      "scf.yield"(%2) : (tensor<i32>) -> ()
    }) : (i1) -> tensor<i32>
    "func.return"(%0) : (tensor<i32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
