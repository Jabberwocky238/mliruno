#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.bounds`: Represents normalized bounds information for acc data clause.
///
/// This operation is used to record bounds used in acc data clause in a
/// normalized fashion (zero-based). This works well with the `PointerLikeType`
/// requirement in data clauses - since a `lowerbound` of 0 means looking
/// at data at the zero offset from pointer.
///
/// The operation must have an `upperbound` or `extent` (or both are allowed -
/// but not checked for consistency). When the source language's arrays are
/// not zero-based, the `startIdx` must specify the zero-position index.
///
/// The `stride` represents the distance between consecutive elements. For
/// multi-dimensional arrays, the `stride` for each outer dimension must account
/// for the complete size of all inner dimensions.
///
/// The `strideInBytes` flag indicates that the `stride` is specified in bytes
/// rather than the number of elements.
///
/// Examples below show copying a slice of 10-element array except first element.
/// Note that the examples use extent in data clause for C++ and upperbound
/// for Fortran (as per 2.7.1). To simplify examples, the constants are used
/// directly in the acc.bounds operands - this is not the syntax of operation.
///
/// C++:
/// ```text
/// int array[10];
/// #pragma acc copy(array[1:9])
/// ```
/// =>
/// ```mlir
/// acc.bounds lb(1) ub(9) extent(9) startIdx(0) stride(1)
/// ```
///
/// Fortran:
/// ```text
/// integer :: array(1:10)
/// !$acc copy(array(2:10))
/// ```
/// =>
/// ```mlir
/// acc.bounds lb(1) ub(9) extent(9) startIdx(1) stride(1)
/// ```
#[mlir::op(
    "acc.bounds",
    format = "oilist(`lowerbound` `(` $lowerbound `:` type($lowerbound) `)` | `upperbound` `(` $upperbound `:` type($upperbound) `)` | `extent` `(` $extent `:` type($extent) `)` | `stride` `(` $stride `:` type($stride) `)` | `startIdx` `(` $startIdx `:` type($startIdx) `)`) attr-dict",
    results(result),
    traits(AttrSizedOperandSegments),
    effects(),
    ods("strideInBytes" = C::Bool),
    types(
        "lowerbound" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "upperbound" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "extent" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "stride" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "startIdx" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "result" = Tp::Dialect("acc.data_bounds_ty")
    )
)]
pub struct DataBoundsOp<'a> {
    #[slot(lowerbound_ty)]
    pub lowerbound: Vec<ValueId>,
    #[slot(upperbound_ty)]
    pub upperbound: Vec<ValueId>,
    #[slot(extent_ty)]
    pub extent: Vec<ValueId>,
    #[slot(stride_ty)]
    pub stride: Vec<ValueId>,
    #[slot(start_idx_ty, name = "startIdx")]
    pub start_idx: Vec<ValueId>,
    #[attr(name = "strideInBytes", default = "false")]
    pub stride_in_bytes: Option<Attribute<'a>>,
    pub lowerbound_ty: Vec<Type<'a>>,
    pub upperbound_ty: Vec<Type<'a>>,
    pub extent_ty: Vec<Type<'a>>,
    pub stride_ty: Vec<Type<'a>>,
    pub start_idx_ty: Vec<Type<'a>>,
    #[dtype(is = "!acc.data_bounds_ty")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bounds_accept_0 {
            input: r#"func.func @test_accbounds_sink(%arg0: memref<10xf32>) {
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %bounds = acc.bounds lowerbound(%c0 : index) upperbound(%c10 : index)
  acc.serial {
    %copy = acc.copyin varPtr(%arg0 : memref<10xf32>) bounds(%bounds) -> memref<10xf32>
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_accbounds_sink(%arg0: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %0 = acc.bounds lowerbound(%c0 : index) upperbound(%c10 : index)
    acc.serial {
      %1 = acc.copyin varPtr(%arg0 : memref<10xf32>) bounds(%0) -> memref<10xf32>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_accbounds_sink"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "acc.bounds"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>, strideInBytes = false}> : (index, index) -> !acc.data_bounds_ty
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %3 = "acc.copyin"(%arg0, %2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = f32}> : (memref<10xf32>, !acc.data_bounds_ty) -> memref<10xf32>
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bounds_accept_1 {
            input: r#"func.func @test_accbounds_rematerialize(%arg0: memref<10xf32>) {
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %bounds = acc.bounds lowerbound(%c0 : index) upperbound(%c10 : index)
  %copy_outer = acc.copyin varPtr(%arg0 : memref<10xf32>) bounds(%bounds) -> memref<10xf32>
  acc.serial {
    %copy_inner = acc.copyin varPtr(%arg0 : memref<10xf32>) bounds(%bounds) -> memref<10xf32>
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_accbounds_rematerialize(%arg0: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %0 = acc.bounds lowerbound(%c0 : index) upperbound(%c10 : index)
    %1 = acc.copyin varPtr(%arg0 : memref<10xf32>) bounds(%0) -> memref<10xf32>
    acc.serial {
      %2 = acc.copyin varPtr(%arg0 : memref<10xf32>) bounds(%0) -> memref<10xf32>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_accbounds_rematerialize"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "acc.bounds"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>, strideInBytes = false}> : (index, index) -> !acc.data_bounds_ty
    %3 = "acc.copyin"(%arg0, %2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = f32}> : (memref<10xf32>, !acc.data_bounds_ty) -> memref<10xf32>
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %4 = "acc.copyin"(%arg0, %2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = f32}> : (memref<10xf32>, !acc.data_bounds_ty) -> memref<10xf32>
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bounds_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_accbounds_sink"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "acc.bounds"(%1) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 0>, strideInBytes = false}> : (index) -> !acc.data_bounds_ty
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %3 = "acc.copyin"(%arg0, %2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = f32}> : (memref<10xf32>, !acc.data_bounds_ty) -> memref<10xf32>
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_accbounds_sink(%arg0: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %0 = acc.bounds upperbound(%c10 : index)
    acc.serial {
      %1 = acc.copyin varPtr(%arg0 : memref<10xf32>) bounds(%0) -> memref<10xf32>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_accbounds_sink"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "acc.bounds"(%1) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 0>, strideInBytes = false}> : (index) -> !acc.data_bounds_ty
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %3 = "acc.copyin"(%arg0, %2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = f32}> : (memref<10xf32>, !acc.data_bounds_ty) -> memref<10xf32>
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify bounds_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_accbounds_sink"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "acc.bounds"(%0, %1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0>, strideInBytes = false}> : (index, index, memref<10xf32>) -> !acc.data_bounds_ty
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %3 = "acc.copyin"(%arg0, %2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = f32}> : (memref<10xf32>, !acc.data_bounds_ty) -> memref<10xf32>
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.bounds' op operand #2 must be integer or index, but got 'memref<10xf32>'"#,
        }
        reject_verify bounds_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_accbounds_sink"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "acc.bounds"(%0, %1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 1>, strideInBytes = false}> : (index, index, memref<10xf32>) -> !acc.data_bounds_ty
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %3 = "acc.copyin"(%arg0, %2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = f32}> : (memref<10xf32>, !acc.data_bounds_ty) -> memref<10xf32>
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.bounds' op operand #2 must be integer or index, but got 'memref<10xf32>'"#,
        }
        reject_verify bounds_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_accbounds_sink"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "acc.bounds"(%0, %1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 1, 0>, strideInBytes = false}> : (index, index, memref<10xf32>) -> !acc.data_bounds_ty
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %3 = "acc.copyin"(%arg0, %2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = f32}> : (memref<10xf32>, !acc.data_bounds_ty) -> memref<10xf32>
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.bounds' op operand #2 must be integer or index, but got 'memref<10xf32>'"#,
        }
        reject_verify bounds_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_accbounds_sink"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "acc.bounds"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 0>, strideInBytes = false}> : (index) -> !acc.data_bounds_ty
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %3 = "acc.copyin"(%arg0, %2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = f32}> : (memref<10xf32>, !acc.data_bounds_ty) -> memref<10xf32>
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected extent or upperbound."#,
        }
    }
}
