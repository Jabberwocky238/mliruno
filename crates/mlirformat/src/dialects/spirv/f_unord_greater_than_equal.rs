#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.FUnordGreaterThanEqual`: Floating-point comparison if operands are unordered or Operand 1 is     greater than or equal to Operand 2.
///
/// Result Type must be a scalar or vector of Boolean type.
///
/// The type of Operand 1 and Operand 2  must be a scalar or vector of
/// floating-point type.  They must have the same type, and they must have
/// the same number of components as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.FUnordGreaterThanEqual %0, %1 : f32
/// %5 = spirv.FUnordGreaterThanEqual %2, %3 : vector<4xf32>
/// ```
#[mlir::op("spirv.FUnordGreaterThanEqual", format = "$operand1 `,` $operand2 `:` type($operand1) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultShape, SameTypeOperands), effects(), kinds(results = [K::BoolLike]))]
pub struct FUnordGreaterThanEqualOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand1_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    #[dtype(i1 = operand1_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept funordgreaterthanequal_written {
            input: r#"func.func @f(%a0: f32, %a1: f32) {
  %r = "spirv.FUnordGreaterThanEqual"(%a0, %a1) : (f32, f32) -> i1
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: f32) {
    %0 = spirv.FUnordGreaterThanEqual %arg0, %arg1 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "spirv.FUnordGreaterThanEqual"(%arg0, %arg1) : (f32, f32) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
