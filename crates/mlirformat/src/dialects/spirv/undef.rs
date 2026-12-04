#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Undef`: Make an intermediate object whose value is undefined.
///
/// Result Type is the type of object to make.
///
/// Each consumption of Result `<id>` yields an arbitrary, possibly different
/// bit pattern or abstract value resulting in possibly different concrete,
/// abstract, or opaque values.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.Undef : f32
/// %1 = spirv.Undef : !spirv.struct<!spirv.array<4 x vector<4xi32>>>
/// ```
#[mlir::op("spirv.Undef", format = "attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct UndefOp<'a> {
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept undef_accept_0 {
            input: r#"func.func @undef() -> () {
  %0 = spirv.Undef : f32
  %1 = spirv.Undef : vector<4xf32>
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @undef() {
    %0 = spirv.Undef : f32
    %1 = spirv.Undef : vector<4xf32>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "undef"}> ({
    %0 = "spirv.Undef"() : () -> f32
    %1 = "spirv.Undef"() : () -> vector<4xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept undef_accept_1 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @ignore_unused_undef() -> () "None" {
    %0 = spirv.Undef : f32
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @ignore_unused_undef() "None" {
      %0 = spirv.Undef : f32
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "ignore_unused_undef"}> ({
      %0 = "spirv.Undef"() : () -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept undef_accept_2 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @insertCoopMatrix(%value : f32) -> !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA> "None" {
    %0 = spirv.Undef : !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>
    %1 = spirv.CompositeInsert %value, %0[0 : i32] : f32 into !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>

    spirv.ReturnValue %1 : !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @insertCoopMatrix(%arg0: f32) -> !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA> "None" {
      %0 = spirv.Undef : !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>
      %1 = spirv.CompositeInsert %arg0, %0[0 : i32] : f32 into !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>
      spirv.ReturnValue %1 : !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>, sym_name = "insertCoopMatrix"}> ({
    ^bb0(%arg0: f32):
      %0 = "spirv.Undef"() : () -> !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>
      %1 = "spirv.CompositeInsert"(%arg0, %0) <{indices = [0 : i32]}> : (f32, !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>) -> !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>
      "spirv.ReturnValue"(%1) : (!spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
