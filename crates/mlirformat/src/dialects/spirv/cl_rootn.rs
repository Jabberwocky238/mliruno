#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.rootn`: Compute the n-th root of x, where n is an integer.
///
/// Result is the n-th root of x, where n is an integer.
///
/// The operand x must be a scalar or vector whose component type is
/// floating-point.
///
/// The n operand must be a scalar or vector with integer component type.
/// The number of components in x and n must be the same.
///
/// Result Type must be the same type as the type of x. Results are computed
/// per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.CL.rootn %0, %1 : f32, i32 -> f32
/// %2 = spirv.CL.rootn %0, %1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
/// ```
#[mlir::op("spirv.CL.rootn", format = "attr-dict $x `,` $n `:` type($x) `,` type($n) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CLRootnOp<'a> {
    #[slot(result)]
    pub x: ValueId,
    #[slot(n_ty)]
    pub n: ValueId,
    pub n_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cl_rootn_accept_0 {
            input: r#"func.func @rootn(%arg0 : f32, %arg1 : i32) -> () {
  %0 = spirv.CL.rootn %arg0, %arg1 : f32, i32 -> f32
  return
}
"#,
            custom: r#"module {
  func.func @rootn(%arg0: f32, %arg1: i32) {
    %0 = spirv.CL.rootn %arg0, %arg1 : f32, i32 -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, i32) -> (), sym_name = "rootn"}> ({
  ^bb0(%arg0: f32, %arg1: i32):
    %0 = "spirv.CL.rootn"(%arg0, %arg1) : (f32, i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cl_rootn_accept_1 {
            input: r#"func.func @rootn_vec(%arg0 : vector<3xf32>, %arg1 : vector<3xi32>) -> () {
  %0 = spirv.CL.rootn %arg0, %arg1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
  return
}
"#,
            custom: r#"module {
  func.func @rootn_vec(%arg0: vector<3xf32>, %arg1: vector<3xi32>) {
    %0 = spirv.CL.rootn %arg0, %arg1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xf32>, vector<3xi32>) -> (), sym_name = "rootn_vec"}> ({
  ^bb0(%arg0: vector<3xf32>, %arg1: vector<3xi32>):
    %0 = "spirv.CL.rootn"(%arg0, %arg1) : (vector<3xf32>, vector<3xi32>) -> vector<3xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify cl_rootn_reject_verify_2 {
            input: r#"func.func @rootn_wrong_type_scalar(%arg0 : f32, %arg1 : vector<2xi32>) -> () {
  %0 = spirv.CL.rootn %arg0, %arg1 : f32, vector<2xi32> -> f32
  return
}
"#,
            error: r#"'spirv.CL.rootn' op operands must both be scalars or vectors"#,
        }
        reject_verify cl_rootn_reject_verify_3 {
            input: r#"func.func @rootn_wrong_type_vec(%arg0 : vector<3xf32>, %arg1 : vector<2xi32>) -> () {
  %0 = spirv.CL.rootn %arg0, %arg1 : vector<3xf32>, vector<2xi32> -> vector<3xf32>
  return
}
"#,
            error: r#"'spirv.CL.rootn' op operands must have the same number of elements"#,
        }
    }
}
