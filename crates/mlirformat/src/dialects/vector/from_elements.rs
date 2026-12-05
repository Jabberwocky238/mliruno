#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.from_elements`: operation that defines a vector from scalar elements
///
/// This operation defines a vector from one or multiple scalar elements. The
/// scalar elements are arranged in row-major within the vector. The number of
/// elements must match the number of elements in the result type. All elements
/// must have the same type, which must match the element type of the result
/// vector type. Scalable vectors are not supported.
///
/// Examples:
///
/// ```mlir
/// // Define a 0-D vector.
/// %0 = vector.from_elements %f1 : vector<f32>
/// // [%f1]
///
/// // Define a 1-D vector.
/// %1 = vector.from_elements %f1, %f2 : vector<2xf32>
/// // [%f1, %f2]
///
/// // Define a 2-D vector.
/// %2 = vector.from_elements %f1, %f2, %f3, %f4, %f5, %f6 : vector<2x3xf32>
/// // [[%f1, %f2, %f3], [%f4, %f5, %f6]]
///
/// // Define a 3-D vector.
/// %3 = vector.from_elements %f1, %f2, %f3, %f4, %f5, %f6 : vector<3x1x2xf32>
/// // [[[%f1, %f2]], [[%f3, %f4]], [[%f5, %f6]]]
/// ```
#[mlir::op(
    "vector.from_elements",
    verifier,
    format = "$elements attr-dict `:` type($dest)",
    results(dest),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Vector]),
    types(
        "elements" = Tp::Not(&Tp::Token),
        "dest" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct FromElementsOp<'a> {
    #[slot(elements_ty)]
    pub elements: Vec<ValueId>,
    #[dtype(el = dest)]
    pub elements_ty: Vec<Type<'a>>,
    pub dest: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for FromElementsOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some(&r) = ssa.results(op).first() {
                let r = ssa.value_type(r);
                if r.element_count() != Some(ssa.operands(op).len()) || ssa.operands(op).iter().any(|v| ssa.value_type(*v) != r.element_type()) {
                    return Err("failed to verify that shaped type 'dest' matches 'elements' element count and types".into());
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept from_elements_accept_0 {
            input: r#"func.func @main() {
  %2 = spirv.Constant -5 : si32
  %3 = vector.from_elements %2 : vector<1xsi32>
  return
}
"#,
            custom: r#"module {
  func.func @main() {
    %cst-5_si32 = spirv.Constant -5 : si32
    %0 = vector.from_elements %cst-5_si32 : vector<1xsi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "spirv.Constant"() <{value = -5 : si32}> : () -> si32
    %1 = "vector.from_elements"(%0) : (si32) -> vector<1xsi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept from_elements_accept_1 {
            input: r#"func.func @from_elements_0d(%arg0: f32) -> vector<f32> {
  %0 = vector.from_elements %arg0 : vector<f32>
  return %0 : vector<f32>
}
"#,
            custom: r#"module {
  func.func @from_elements_0d(%arg0: f32) -> vector<f32> {
    %0 = vector.from_elements %arg0 : vector<f32>
    return %0 : vector<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> vector<f32>, sym_name = "from_elements_0d"}> ({
  ^bb0(%arg0: f32):
    %0 = "vector.from_elements"(%arg0) : (f32) -> vector<f32>
    "func.return"(%0) : (vector<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept from_elements_accept_2 {
            input: r#"func.func @from_elements_1d(%arg0: f32, %arg1: f32) -> vector<3xf32> {
  %0 = vector.from_elements %arg0, %arg1, %arg0 : vector<3xf32>
  return %0 : vector<3xf32>
}
"#,
            custom: r#"module {
  func.func @from_elements_1d(%arg0: f32, %arg1: f32) -> vector<3xf32> {
    %0 = vector.from_elements %arg0, %arg1, %arg0 : vector<3xf32>
    return %0 : vector<3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> vector<3xf32>, sym_name = "from_elements_1d"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "vector.from_elements"(%arg0, %arg1, %arg0) : (f32, f32, f32) -> vector<3xf32>
    "func.return"(%0) : (vector<3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify from_elements_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "spirv.Constant"() <{value = -5 : si32}> : () -> si32
    %1 = "vector.from_elements"() : () -> vector<1xsi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'vector.from_elements' op failed to verify that shaped type 'dest' matches 'elements' element count and types"#,
        }
    }
}
