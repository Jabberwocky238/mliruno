#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.insert_strided_slice`: strided_slice operation
///
/// Takes a k-D valueToStore vector, an n-D destination vector (n >= k), n-sized
/// `offsets` integer array attribute, a k-sized `strides` integer array attribute
/// and inserts the k-D valueToStore vector as a strided subvector at the proper offset
/// into the n-D destination vector.
///
/// At the moment strides must contain only 1s.
///
/// Returns an n-D vector that is a copy of the n-D destination vector in which
/// the last k-D dimensions contain the k-D valueToStore vector elements strided at
/// the proper location as specified by the offsets.
///
/// Example:
///
/// ```mlir
/// %2 = vector.insert_strided_slice %0, %1
///     {offsets = [0, 0, 2], strides = [1, 1]}:
///   vector<2x4xf32> into vector<16x4x8xf32>
/// ```
#[mlir::op(
    "vector.insert_strided_slice",
    format = "$valueToStore `,` $dest attr-dict `:` type($valueToStore) `into` type($dest)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "valueToStore" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "dest" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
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
pub struct InsertStridedSliceOp<'a> {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(result)]
    pub dest: ValueId,
    pub offsets: Attribute<'a>,
    pub strides: Attribute<'a>,
    pub value_to_store_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept insert_strided_slice_accept_0 {
            input: r#"func.func @insert_size1_vector(%arg0 : vector<1xf32>, %arg1: vector<3xf32>) -> vector<3xf32> {
  %1 = vector.insert_strided_slice %arg0, %arg1 {offsets = [2], strides = [1]} : vector<1xf32> into vector<3xf32>
  return %1 : vector<3xf32>
}
"#,
            custom: r#"module {
  func.func @insert_size1_vector(%arg0: vector<1xf32>, %arg1: vector<3xf32>) -> vector<3xf32> {
    %0 = vector.insert_strided_slice %arg0, %arg1 {offsets = [2], strides = [1]} : vector<1xf32> into vector<3xf32>
    return %0 : vector<3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<1xf32>, vector<3xf32>) -> vector<3xf32>, sym_name = "insert_size1_vector"}> ({
  ^bb0(%arg0: vector<1xf32>, %arg1: vector<3xf32>):
    %0 = "vector.insert_strided_slice"(%arg0, %arg1) <{offsets = [2], strides = [1]}> : (vector<1xf32>, vector<3xf32>) -> vector<3xf32>
    "func.return"(%0) : (vector<3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_strided_slice_accept_1 {
            input: r#"func.func @insert_strided_slice(%arg0: vector<2xf32>, %arg1: vector<4xf32>) -> vector<4xf32> {
  %0 = vector.insert_strided_slice %arg0, %arg1 {offsets = [1], strides = [1]} : vector<2xf32> into vector<4xf32>
  return %0 : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @insert_strided_slice(%arg0: vector<2xf32>, %arg1: vector<4xf32>) -> vector<4xf32> {
    %0 = vector.insert_strided_slice %arg0, %arg1 {offsets = [1], strides = [1]} : vector<2xf32> into vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>, vector<4xf32>) -> vector<4xf32>, sym_name = "insert_strided_slice"}> ({
  ^bb0(%arg0: vector<2xf32>, %arg1: vector<4xf32>):
    %0 = "vector.insert_strided_slice"(%arg0, %arg1) <{offsets = [1], strides = [1]}> : (vector<2xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_strided_slice_accept_2 {
            input: r#"func.func @insert_strided_slice_f32_2d_into_2d(%a: vector<2x2xf32>, %b: vector<4x4xf32>) -> vector<4x4xf32> {
  %0 = vector.insert_strided_slice %a, %b {offsets = [2, 2], strides = [1, 1]} : vector<2x2xf32> into vector<4x4xf32>
  return %0 : vector<4x4xf32>
}
"#,
            custom: r#"module {
  func.func @insert_strided_slice_f32_2d_into_2d(%arg0: vector<2x2xf32>, %arg1: vector<4x4xf32>) -> vector<4x4xf32> {
    %0 = vector.insert_strided_slice %arg0, %arg1 {offsets = [2, 2], strides = [1, 1]} : vector<2x2xf32> into vector<4x4xf32>
    return %0 : vector<4x4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2x2xf32>, vector<4x4xf32>) -> vector<4x4xf32>, sym_name = "insert_strided_slice_f32_2d_into_2d"}> ({
  ^bb0(%arg0: vector<2x2xf32>, %arg1: vector<4x4xf32>):
    %0 = "vector.insert_strided_slice"(%arg0, %arg1) <{offsets = [2, 2], strides = [1, 1]}> : (vector<2x2xf32>, vector<4x4xf32>) -> vector<4x4xf32>
    "func.return"(%0) : (vector<4x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
