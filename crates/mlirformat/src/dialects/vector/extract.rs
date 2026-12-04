#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.extract`: extract operation
///
/// Extracts an (n − k)-D result sub-vector from an n-D source vector at a
/// specified k-D position. When n = k, the result degenerates to a scalar
/// element.
///
/// Static and dynamic indices must be greater or equal to zero and less than
/// the size of the corresponding dimension. The result is undefined if any
/// index is out-of-bounds. The value `-1` represents a poison index, which
/// specifies that the extracted element is poison.
///
/// Example:
///
/// ```mlir
/// %1 = vector.extract %0[3]: vector<8x16xf32> from vector<4x8x16xf32>
/// %2 = vector.extract %0[2, 1, 3]: f32 from vector<4x8x16xf32>
/// %4 = vector.extract %0[%a, %b, %c]: f32 from vector<4x8x16xf32>
/// %5 = vector.extract %0[2, %b]: vector<16xf32> from vector<4x8x16xf32>
/// %6 = vector.extract %10[-1, %c]: f32 from vector<4x16xf32>
/// ```
#[mlir::op(
    "vector.extract",
    format = "$source `` custom<DynamicIndexList>($dynamic_position, $static_position) attr-dict `:` type($result) `from` type($source)",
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
    types(
        "source" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "dynamic_position" = Tp::Index,
        "result" = Tp::Not(&Tp::Token)
    )
)]
pub struct ExtractOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dynamic_position_ty)]
    pub dynamic_position: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_position: Attribute<'a>,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub dynamic_position_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extract_accept_0 {
            input: r#"func.func @extract_no_fold_scalar_to_0d(%v: vector<f32>) -> f32 {
  %0 = vector.extract %v[] : f32 from vector<f32>
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @extract_no_fold_scalar_to_0d(%arg0: vector<f32>) -> f32 {
    %0 = vector.extract %arg0[] : f32 from vector<f32>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<f32>) -> f32, sym_name = "extract_no_fold_scalar_to_0d"}> ({
  ^bb0(%arg0: vector<f32>):
    %0 = "vector.extract"(%arg0) <{static_position = array<i64>}> : (vector<f32>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_accept_1 {
            input: r#"func.func @extract_poison_idx(%arg0 : vector<4xf32>) -> f32 {
  %0 = vector.extract %arg0[-1] : f32 from vector<4xf32>
  return %0: f32
}
"#,
            custom: r#"module {
  func.func @extract_poison_idx(%arg0: vector<4xf32>) -> f32 {
    %0 = vector.extract %arg0[-1] : f32 from vector<4xf32>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> f32, sym_name = "extract_poison_idx"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "vector.extract"(%arg0) <{static_position = array<i64: -1>}> : (vector<4xf32>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_accept_2 {
            input: r#"func.func @extract_size1_vector(%arg0 : vector<1xf32>) -> f32 {
  %0 = vector.extract %arg0[0] : f32 from vector<1xf32>
  return %0: f32
}
"#,
            custom: r#"module {
  func.func @extract_size1_vector(%arg0: vector<1xf32>) -> f32 {
    %0 = vector.extract %arg0[0] : f32 from vector<1xf32>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<1xf32>) -> f32, sym_name = "extract_size1_vector"}> ({
  ^bb0(%arg0: vector<1xf32>):
    %0 = "vector.extract"(%arg0) <{static_position = array<i64: 0>}> : (vector<1xf32>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_cover_0 {
            input: r#"func.func @extract_dynamic(%arg0 : vector<4xf32>, %id : index) -> f32 {
  %0 = vector.extract %arg0[%id] : f32 from vector<4xf32>
  return %0: f32
}
"#,
            custom: r#"module {
  func.func @extract_dynamic(%arg0: vector<4xf32>, %arg1: index) -> f32 {
    %0 = vector.extract %arg0[%arg1] : f32 from vector<4xf32>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, index) -> f32, sym_name = "extract_dynamic"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: index):
    %0 = "vector.extract"(%arg0, %arg1) <{static_position = array<i64: -9223372036854775808>}> : (vector<4xf32>, index) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
