#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INotEqual`: Integer comparison for inequality.
///
/// Result Type must be a scalar or vector of Boolean type.
///
/// The type of Operand 1 and Operand 2  must be a scalar or vector of
/// integer type.  They must have the same component width, and they must
/// have the same number of components as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.INotEqual %0, %1 : i32
/// %5 = spirv.INotEqual %2, %3 : vector<4xi32>
///
/// ```
#[mlir::op("spirv.INotEqual", format = "$operand1 `,` $operand2 `:` type($operand1) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, SameOperandsAndResultShape, SameTypeOperands, UsableInSpecConstantOp), effects(), kinds(results = [K::BoolLike]))]
pub struct INotEqualOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand1_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    #[dtype(i1 = operand1_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept inotequal_accept_0 {
            input: r#"func.func @inotequal_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi1> {
  %0 = spirv.INotEqual %arg0, %arg1 : vector<4xi32>
  return %0 : vector<4xi1>
}
"#,
            custom: r#"module {
  func.func @inotequal_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi1> {
    %0 = spirv.INotEqual %arg0, %arg1 : vector<4xi32>
    return %0 : vector<4xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi32>) -> vector<4xi1>, sym_name = "inotequal_vector"}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: vector<4xi32>):
    %0 = "spirv.INotEqual"(%arg0, %arg1) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
    "func.return"(%0) : (vector<4xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept inotequal_accept_1 {
            input: r#"func.func @convert_logical_not_to_equal(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi1> {
  %2 = spirv.INotEqual %arg0, %arg1 : vector<3xi64>
  %3 = spirv.LogicalNot %2 : vector<3xi1>
  spirv.ReturnValue %3 : vector<3xi1>
}
"#,
            custom: r#"module {
  func.func @convert_logical_not_to_equal(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi1> {
    %0 = spirv.INotEqual %arg0, %arg1 : vector<3xi64>
    %1 = spirv.LogicalNot %0 : vector<3xi1>
    spirv.ReturnValue %1 : vector<3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi1>, sym_name = "convert_logical_not_to_equal"}> ({
  ^bb0(%arg0: vector<3xi64>, %arg1: vector<3xi64>):
    %0 = "spirv.INotEqual"(%arg0, %arg1) : (vector<3xi64>, vector<3xi64>) -> vector<3xi1>
    %1 = "spirv.LogicalNot"(%0) : (vector<3xi1>) -> vector<3xi1>
    "spirv.ReturnValue"(%1) : (vector<3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept inotequal_accept_2 {
            input: r#"func.func @convert_logical_not_parent_multi_use(%arg0: vector<3xi64>, %arg1: vector<3xi64>, %arg2: !spirv.ptr<vector<3xi1>, Uniform>) -> vector<3xi1> {
  %0 = spirv.INotEqual %arg0, %arg1 : vector<3xi64>
  %1 = spirv.LogicalNot %0 : vector<3xi1>
  spirv.Store "Uniform" %arg2, %0 : vector<3xi1>
  spirv.ReturnValue %1 : vector<3xi1>
}
"#,
            custom: r#"module {
  func.func @convert_logical_not_parent_multi_use(%arg0: vector<3xi64>, %arg1: vector<3xi64>, %arg2: !spirv.ptr<vector<3xi1>, Uniform>) -> vector<3xi1> {
    %0 = spirv.INotEqual %arg0, %arg1 : vector<3xi64>
    %1 = spirv.LogicalNot %0 : vector<3xi1>
    spirv.Store "Uniform" %arg2, %0 : vector<3xi1>
    spirv.ReturnValue %1 : vector<3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>, !spirv.ptr<vector<3xi1>, Uniform>) -> vector<3xi1>, sym_name = "convert_logical_not_parent_multi_use"}> ({
  ^bb0(%arg0: vector<3xi64>, %arg1: vector<3xi64>, %arg2: !spirv.ptr<vector<3xi1>, Uniform>):
    %0 = "spirv.INotEqual"(%arg0, %arg1) : (vector<3xi64>, vector<3xi64>) -> vector<3xi1>
    %1 = "spirv.LogicalNot"(%0) : (vector<3xi1>) -> vector<3xi1>
    "spirv.Store"(%arg2, %0) : (!spirv.ptr<vector<3xi1>, Uniform>, vector<3xi1>) -> ()
    "spirv.ReturnValue"(%1) : (vector<3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
