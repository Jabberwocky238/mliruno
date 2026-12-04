#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.IsInf`: Result is true if x is an IEEE Inf, otherwise result is false
///
/// Result Type must be a scalar or vector of Boolean type.
///
/// x must be a scalar or vector of floating-point type.  It must have the
/// same number of components as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.IsInf %0: f32
/// %3 = spirv.IsInf %1: vector<4xf32>
/// ```
#[mlir::op("spirv.IsInf", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultShape, SameTypeOperands), effects(), kinds(results = [K::BoolLike]))]
pub struct IsInfOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    #[dtype(i1 = operand_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept isinf_accept_0 {
            input: r#"func.func @isinf_scalar(%arg0: f32) -> i1 {
  %0 = spirv.IsInf %arg0 : f32
  return %0 : i1
}

func.func @isinf_vector(%arg0: vector<2xf32>) -> vector<2xi1> {
  %0 = spirv.IsInf %arg0 : vector<2xf32>
  return %0 : vector<2xi1>
}
"#,
            custom: r#"module {
  func.func @isinf_scalar(%arg0: f32) -> i1 {
    %0 = spirv.IsInf %arg0 : f32
    return %0 : i1
  }
  func.func @isinf_vector(%arg0: vector<2xf32>) -> vector<2xi1> {
    %0 = spirv.IsInf %arg0 : vector<2xf32>
    return %0 : vector<2xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> i1, sym_name = "isinf_scalar"}> ({
  ^bb0(%arg1: f32):
    %1 = "spirv.IsInf"(%arg1) : (f32) -> i1
    "func.return"(%1) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf32>) -> vector<2xi1>, sym_name = "isinf_vector"}> ({
  ^bb0(%arg0: vector<2xf32>):
    %0 = "spirv.IsInf"(%arg0) : (vector<2xf32>) -> vector<2xi1>
    "func.return"(%0) : (vector<2xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
