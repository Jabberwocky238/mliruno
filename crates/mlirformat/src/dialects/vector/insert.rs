#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.insert`: insert operation
///
/// Inserts an (n - k)-D sub-vector (value-to-store) into an n-D destination
/// vector at a specified k-D position. When n = 0, value-to-store degenerates
/// to a scalar element inserted into the n-D destination vector.
///
/// Static and dynamic indices must be greater or equal to zero and less than
/// the size of the corresponding dimension. The result is undefined if any
/// index is out-of-bounds. The value `-1` represents a poison index, which
/// specifies that the resulting vector is poison.
///
/// Example:
///
/// ```mlir
/// %2 = vector.insert %0, %1[3] : vector<8x16xf32> into vector<4x8x16xf32>
/// %5 = vector.insert %3, %4[2, 1, 3] : f32 into vector<4x8x16xf32>
/// %11 = vector.insert %9, %10[%a, %b, %c] : f32 into vector<4x8x16xf32>
/// %12 = vector.insert %4, %10[2, %b] : vector<16xf32> into vector<4x8x16xf32>
/// %13 = vector.insert %20, %1[-1, %c] : f32 into vector<4x16xf32>
/// ```
#[mlir::op(
    "vector.insert",
    format = "$valueToStore `,` $dest custom<DynamicIndexList>($dynamic_position, $static_position) attr-dict `:` type($valueToStore) `into` type($dest)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("static_position" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    }),
    kinds(results = [K::Vector]),
    types(
        "valueToStore" = Tp::Not(&Tp::Token),
        "dest" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "dynamic_position" = Tp::Index,
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches("all of {dest, result} have same type" = Same(
        What::Type,
        &[
            "dest",
            "result"
        ]
    ))
)]
pub struct InsertOp<'a> {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(result)]
    pub dest: ValueId,
    #[slot(dynamic_position_ty)]
    pub dynamic_position: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_position: Attribute<'a>,
    pub value_to_store_ty: Type<'a>,
    #[dtype(is = index)]
    pub dynamic_position_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept insert_accept_0 {
            input: r#"func.func @insert(%arg0 : vector<4xf32>, %arg1: f32) -> vector<4xf32> {
  %1 = vector.insert %arg1, %arg0[2] : f32 into vector<4xf32>
  return %1: vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @insert(%arg0: vector<4xf32>, %arg1: f32) -> vector<4xf32> {
    %0 = vector.insert %arg1, %arg0 [2] : f32 into vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, f32) -> vector<4xf32>, sym_name = "insert"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: f32):
    %0 = "vector.insert"(%arg1, %arg0) <{static_position = array<i64: 2>}> : (f32, vector<4xf32>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_accept_1 {
            input: r#"func.func @insert_scalar_into_vec_0d(%src: f32, %dst: vector<f32>) -> vector<f32> {
  %0 = vector.insert %src, %dst[] : f32 into vector<f32>
  return %0 : vector<f32>
}
"#,
            custom: r#"module {
  func.func @insert_scalar_into_vec_0d(%arg0: f32, %arg1: vector<f32>) -> vector<f32> {
    %0 = vector.insert %arg0, %arg1 [] : f32 into vector<f32>
    return %0 : vector<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, vector<f32>) -> vector<f32>, sym_name = "insert_scalar_into_vec_0d"}> ({
  ^bb0(%arg0: f32, %arg1: vector<f32>):
    %0 = "vector.insert"(%arg0, %arg1) <{static_position = array<i64>}> : (f32, vector<f32>) -> vector<f32>
    "func.return"(%0) : (vector<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_accept_2 {
            input: r#"func.func @insert_poison_idx(%arg0 : vector<4xf32>, %arg1: f32) -> vector<4xf32> {
  %1 = vector.insert %arg1, %arg0[-1] : f32 into vector<4xf32>
  return %1: vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @insert_poison_idx(%arg0: vector<4xf32>, %arg1: f32) -> vector<4xf32> {
    %0 = vector.insert %arg1, %arg0 [-1] : f32 into vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, f32) -> vector<4xf32>, sym_name = "insert_poison_idx"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: f32):
    %0 = "vector.insert"(%arg1, %arg0) <{static_position = array<i64: -1>}> : (f32, vector<4xf32>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_cover_0 {
            input: r#"func.func @insert_dynamic(%val: f32, %arg0 : vector<4xf32>, %id : index) -> vector<4xf32> {
  %0 = vector.insert %val, %arg0[%id] : f32 into vector<4xf32>
  return %0: vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @insert_dynamic(%arg0: f32, %arg1: vector<4xf32>, %arg2: index) -> vector<4xf32> {
    %0 = vector.insert %arg0, %arg1 [%arg2] : f32 into vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, vector<4xf32>, index) -> vector<4xf32>, sym_name = "insert_dynamic"}> ({
  ^bb0(%arg0: f32, %arg1: vector<4xf32>, %arg2: index):
    %0 = "vector.insert"(%arg0, %arg1, %arg2) <{static_position = array<i64: -9223372036854775808>}> : (f32, vector<4xf32>, index) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
