#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from vector.gen.rs ----

/// `vector.vscale`: Load vector scale size
///
/// The `vscale` op returns the scale of the scalable vectors, a positive
/// integer value that is constant at runtime but unknown at compile-time.
/// The scale of the vector indicates the multiplicity of the vectors and
/// vector operations. For example, a `vector<[4]xi32>` is equivalent to
/// `vscale` consecutive `vector<4xi32>`; and an operation on a
/// `vector<[4]xi32>` is equivalent to performing that operation `vscale`
/// times, once on each `<4xi32>` segment of the scalable vector. The `vscale`
/// op can be used to calculate the step in vector-length agnostic (VLA) loops.
/// Right now we only support one contiguous set of scalable dimensions, all of
/// them grouped and scaled with the value returned by 'vscale'.
#[mlir::op(
    "vector.vscale",
    asm_name = "vscale",
    format = "attr-dict",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Index]),
    types("res" = Tp::Index)
)]
pub struct VectorScaleOp<'a> {
    #[dtype(is = index)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept vscale_accept_0 {
            input: r#"func.func @get_vector_scale() -> index {
  %0 = vector.vscale
  return %0 : index
}
"#,
            custom: r#"module {
  func.func @get_vector_scale() -> index {
    %vscale = vector.vscale
    return %vscale : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "get_vector_scale"}> ({
    %0 = "vector.vscale"() : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vscale_accept_1 {
            input: r#"func.func @test_vscale_constant_names() {
  %vscale = vector.vscale
  %c8 = arith.constant 8 : index
  %0 = arith.muli %vscale, %c8 : index
  %c10 = arith.constant 10 : index
  %1 = arith.muli %c10, %vscale : index
  return
}
"#,
            custom: r#"module {
  func.func @test_vscale_constant_names() {
    %vscale = vector.vscale
    %c8 = arith.constant 8 : index
    %c8_vscale = arith.muli %vscale, %c8 : index
    %c10 = arith.constant 10 : index
    %c10_vscale = arith.muli %c10, %vscale : index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_vscale_constant_names"}> ({
    %0 = "vector.vscale"() : () -> index
    %1 = "arith.constant"() <{value = 8 : index}> : () -> index
    %2 = "arith.muli"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "arith.muli"(%3, %0) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vscale_accept_2 {
            input: r#"func.func @create_vector_mask_to_constant_mask_scalable_all_true() -> (vector<8x[16]xi1>) {
  %c8 = arith.constant 8 : index
  %c16 = arith.constant 16 : index
  %0 = vector.vscale
  %1 = arith.muli %0, %c16 : index
  %10 = vector.create_mask %c8, %1 : vector<8x[16]xi1>
  return %10 : vector<8x[16]xi1>
}
"#,
            custom: r#"module {
  func.func @create_vector_mask_to_constant_mask_scalable_all_true() -> vector<8x[16]xi1> {
    %c8 = arith.constant 8 : index
    %c16 = arith.constant 16 : index
    %vscale = vector.vscale
    %c16_vscale = arith.muli %vscale, %c16 : index
    %0 = vector.create_mask %c8, %c16_vscale : vector<8x[16]xi1>
    return %0 : vector<8x[16]xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> vector<8x[16]xi1>, sym_name = "create_vector_mask_to_constant_mask_scalable_all_true"}> ({
    %0 = "arith.constant"() <{value = 8 : index}> : () -> index
    %1 = "arith.constant"() <{value = 16 : index}> : () -> index
    %2 = "vector.vscale"() : () -> index
    %3 = "arith.muli"(%2, %1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %4 = "vector.create_mask"(%0, %3) : (index, index) -> vector<8x[16]xi1>
    "func.return"(%4) : (vector<8x[16]xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
