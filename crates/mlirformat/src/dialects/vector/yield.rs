#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.yield`: Terminates and yields values from vector regions.
///
/// "vector.yield" yields an SSA value from the Vector dialect op region and
/// terminates the regions. The semantics of how the values are yielded is
/// defined by the parent operation.
/// If "vector.yield" has any operands, the operands must correspond to the
/// parent operation's results.
/// If the parent operation defines no value the vector.yield may be omitted
/// when printing the region.
#[mlir::op(
    "vector.yield",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("operands" = Tp::Not(&Tp::Token))
)]
pub struct YieldOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
            input: r#"func.func @empty_vector_mask_with_return(%a : vector<8xf32>, %mask : vector<8xi1>) -> vector<8xf32> {
  %0 = vector.mask %mask { vector.yield %a : vector<8xf32> } : vector<8xi1> -> vector<8xf32>
  return %0 : vector<8xf32>
}
"#,
            custom: r#"module {
  func.func @empty_vector_mask_with_return(%arg0: vector<8xf32>, %arg1: vector<8xi1>) -> vector<8xf32> {
    %0 = vector.mask %arg1 { vector.yield %arg0 : vector<8xf32> } : vector<8xi1> -> vector<8xf32>
    return %0 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf32>, vector<8xi1>) -> vector<8xf32>, sym_name = "empty_vector_mask_with_return"}> ({
  ^bb0(%arg0: vector<8xf32>, %arg1: vector<8xi1>):
    %0 = "vector.mask"(%arg1) ({
      "vector.yield"(%arg0) : (vector<8xf32>) -> ()
    }) : (vector<8xi1>) -> vector<8xf32>
    "func.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_1 {
            input: r#"func.func @no_fold_empty_mask_scalar_result_with_passthru(
    %mask : vector<1xi1>, %passthru : i32, %val : i32) -> i32 {
  %result = vector.mask %mask, %passthru { vector.yield %val : i32 } : vector<1xi1> -> i32
  return %result : i32
}
"#,
            custom: r#"module {
  func.func @no_fold_empty_mask_scalar_result_with_passthru(%arg0: vector<1xi1>, %arg1: i32, %arg2: i32) -> i32 {
    %0 = vector.mask %arg0, %arg1 { vector.yield %arg2 : i32 } : vector<1xi1> -> i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<1xi1>, i32, i32) -> i32, sym_name = "no_fold_empty_mask_scalar_result_with_passthru"}> ({
  ^bb0(%arg0: vector<1xi1>, %arg1: i32, %arg2: i32):
    %0 = "vector.mask"(%arg0, %arg1) ({
      "vector.yield"(%arg2) : (i32) -> ()
    }) : (vector<1xi1>, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_2 {
            input: r#"func.func @vector_mask_without_maskable_op(%mask: vector<16x2xi1>, %vec: vector<16x16xf32>) -> vector<16x16xf32> {
  %0 = vector.mask %mask { vector.yield %vec : vector<16x16xf32> } : vector<16x2xi1> -> vector<16x16xf32>
  return %0 : vector<16x16xf32>
}
"#,
            custom: r#"module {
  func.func @vector_mask_without_maskable_op(%arg0: vector<16x2xi1>, %arg1: vector<16x16xf32>) -> vector<16x16xf32> {
    %0 = vector.mask %arg0 { vector.yield %arg1 : vector<16x16xf32> } : vector<16x2xi1> -> vector<16x16xf32>
    return %0 : vector<16x16xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16x2xi1>, vector<16x16xf32>) -> vector<16x16xf32>, sym_name = "vector_mask_without_maskable_op"}> ({
  ^bb0(%arg0: vector<16x2xi1>, %arg1: vector<16x16xf32>):
    %0 = "vector.mask"(%arg0) ({
      "vector.yield"(%arg1) : (vector<16x16xf32>) -> ()
    }) : (vector<16x2xi1>) -> vector<16x16xf32>
    "func.return"(%0) : (vector<16x16xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify yield_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf32>, vector<8xi1>) -> vector<8xf32>, sym_name = "empty_vector_mask_with_return"}> ({
  ^bb0(%arg0: vector<8xf32>, %arg1: vector<8xi1>):
    %0 = "vector.mask"(%arg1) ({
      "vector.yield"() : () -> ()
    }) : (vector<8xi1>) -> vector<8xf32>
    "func.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'vector.mask' op expects number of results to match mask region yielded values"#,
        }
    }
}
