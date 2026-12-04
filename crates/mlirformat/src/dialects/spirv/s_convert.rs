#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SConvert`: Convert signed width.  This is either a truncate or a sign extend.
///
/// Result Type must be a scalar or vector of integer type.
///
/// Signed Value must be a scalar or vector of integer type.  It must have
/// the same number of components as Result Type.  The component width
/// cannot equal the component width in Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.SConvert %0 : i32 to i64
/// %3 = spirv.SConvert %2 : vector<3xi32> to vector<3xi64>
/// ```
#[mlir::op("spirv.SConvert", format = "$operand attr-dict `:` type($operand) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultShape, SignedOp, UsableInSpecConstantOp), effects(), types("operand" = Tp::Or(&[Tp::Int(Some(8), None), Tp::Int(Some(16), None), Tp::Int(Some(32), None), Tp::Int(Some(64), None), Tp::And(&[Tp::Vector, Tp::Rank(Cmp::Ge, 1), Tp::Rank(Cmp::Eq, 1), Tp::FixedVector, Tp::Elem(&Tp::Or(&[Tp::Int(Some(8), None), Tp::Int(Some(16), None), Tp::Int(Some(32), None), Tp::Int(Some(64), None)])), Tp::Or(&[Tp::NumElements(Cmp::Eq, 2), Tp::NumElements(Cmp::Eq, 3), Tp::NumElements(Cmp::Eq, 4), Tp::NumElements(Cmp::Eq, 8), Tp::NumElements(Cmp::Eq, 16)])]), Tp::Dialect("spirv.coopmatrix")]), "result" = Tp::Or(&[Tp::Int(Some(8), None), Tp::Int(Some(16), None), Tp::Int(Some(32), None), Tp::Int(Some(64), None), Tp::And(&[Tp::Vector, Tp::Rank(Cmp::Ge, 1), Tp::Rank(Cmp::Eq, 1), Tp::FixedVector, Tp::Elem(&Tp::Or(&[Tp::Int(Some(8), None), Tp::Int(Some(16), None), Tp::Int(Some(32), None), Tp::Int(Some(64), None)])), Tp::Or(&[Tp::NumElements(Cmp::Eq, 2), Tp::NumElements(Cmp::Eq, 3), Tp::NumElements(Cmp::Eq, 4), Tp::NumElements(Cmp::Eq, 8), Tp::NumElements(Cmp::Eq, 16)])]), Tp::Dialect("spirv.coopmatrix")])))]
pub struct SConvertOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sconvert_accept_0 {
            input: r#"func.func @s_convert_scalar(%arg0 : i32) -> i64 {
  %0 = spirv.SConvert %arg0 : i32 to i64
  spirv.ReturnValue %0 : i64
}
"#,
            custom: r#"module {
  func.func @s_convert_scalar(%arg0: i32) -> i64 {
    %0 = spirv.SConvert %arg0 : i32 to i64
    spirv.ReturnValue %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i64, sym_name = "s_convert_scalar"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.SConvert"(%arg0) : (i32) -> i64
    "spirv.ReturnValue"(%0) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
