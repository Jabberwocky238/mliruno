#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.BitCount`: Count the number of set bits in an object.
///
/// Results are computed per component.
///
/// Result Type must be a scalar or vector of integer type.  The components
/// must be wide enough to hold the unsigned Width of Base as an unsigned
/// value. That is, no sign bit is needed or counted when checking for a
/// wide enough result width.
///
/// Base must be a scalar or vector of integer type.  It must have the same
/// number of components as Result Type.
///
/// The result is the unsigned value that is the number of bits in Base that
/// are 1.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.BitCount %0: i32
/// %3 = spirv.BitCount %1: vector<4xi32>
/// ```
#[mlir::op("spirv.BitCount", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct BitCountOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bitcount_accept_0 {
            input: r#"func.func @bitcount(%arg: i32) -> i32 {
  %0 = spirv.BitCount %arg : i32
  spirv.ReturnValue %0 : i32
}
"#,
            custom: r#"module {
  func.func @bitcount(%arg0: i32) -> i32 {
    %0 = spirv.BitCount %arg0 : i32
    spirv.ReturnValue %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "bitcount"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.BitCount"(%arg0) : (i32) -> i32
    "spirv.ReturnValue"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
