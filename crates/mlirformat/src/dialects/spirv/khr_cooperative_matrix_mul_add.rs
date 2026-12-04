#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::string::String;
use alloc::string::ToString;
use crate::Type;

/// `spirv.KHR.CooperativeMatrixMulAdd`: Returns the result of `(A x B) + C` of matrices A, B, and C
///
/// Linear-algebraic matrix multiply of A by B and then component-wise add C.
/// The order of the operations is implementation-dependent. The internal
/// precision of floating-point operations is defined by the client API. Integer
/// operations used in the multiplication of A by B are performed at the
/// precision of the Result Type and the resulting value will equal the
/// low-order N bits of the correct result R, where N is the result width and R
/// is computed with enough precision to avoid overflow and underflow if the
/// SaturatingAccumulation Cooperative Matrix Operand is not present. If the
/// SaturatingAccumulation Cooperative Matrix Operand is present and overflow or
/// underflow occurs as part of calculating that intermediate result, the result
/// of the instruction is undefined. Integer additions of the elements of that
/// intermediate result with those of C are performed at the precision of Result
/// Type, are exact, and are saturating if the SaturatingAccumulation
/// Cooperative Matrix Operand is present, with the signedness of the saturation
/// being that of the components of Result Type. If the SaturatingAccumulation
/// Cooperative Matrix Operand is not present then the resulting value will
/// equal the low-order N bits of the correct result R, where N is the result
/// width and R is computed with enough precision to avoid overflow and
/// underflow.
///
/// Result Type must be a cooperative matrix type with M rows and N columns
/// whose Use must be MatrixAccumulatorKHR.
///
/// A is a cooperative matrix with M rows and K columns whose Use must be
/// MatrixAKHR.
///
/// B is a cooperative matrix with K rows and N columns whose Use must be
/// MatrixBKHR.
///
/// C is a cooperative matrix with M rows and N columns whose Use must be
/// MatrixAccumulatorKHR.
///
/// The values of M, N, and K must be consistent across the result and operands.
/// This is referred to as an MxNxK matrix multiply.
///
/// A, B, C, and Result Type must have the same scope, and this defines the
/// scope of the operation. A, B, C, and Result Type need not necessarily have
/// the same component type, this is defined by the client API.
///
/// If the Component Type of any matrix operand is an integer type, then its
/// components are treated as signed if the Matrix{A,B,C,Result}SignedComponents
/// Cooperative Matrix Operand is present and are treated as unsigned otherwise.
///
/// Cooperative Matrix Operands is an optional Cooperative Matrix Operand
/// literal. If not present, it is the same as specifying the Cooperative Matrix
/// Operand None.
///
/// For a given dynamic instance of this instruction, all invocations in a given
/// scope instance must be active or all must be inactive (where the scope is
/// the scope of the operation).
///
/// ```text
/// cooperative-matrixmuladd-op ::= ssa-id `=` `spirv.KHR.CooperativeMatrixMulAdd`
///                           ssa-use `,` ssa-use `,` ssa-use
///                           (`<` matrix-operands `>`)? `:`
///                           a-cooperative-matrix-type `,`
///                           b-cooperative-matrix-type `->`
///                             result-cooperative-matrix-type
/// ```
///
/// #### Example:
///
/// ```text
/// %0 = spirv.KHR.CooperativeMatrixMulAdd %matA, %matB, %matC :
///   !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>,
///   !spirv.coopmatrix<4x4xf32, Subgroup, MatrixB> ->
///     !spirv.coopmatrix<4x4xf32, Subgroup, MatrixAcc>
///
/// %1 = spirv.KHR.CooperativeMatrixMulAdd %matA, %matB, %matC, <ASigned | AccSat> :
///   !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>,
///   !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB> ->
///     !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
/// ```
#[mlir::op(
    "spirv.KHR.CooperativeMatrixMulAdd",
    format = "$a `,` $b `,` $c (`,` $matrix_operands^)? attr-dict `:` type($a) `,` type($b) `->` type($c)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("matrix_operands" = C::Dialect("spirv.cooperative_matrix_operands_khr")),
    types(
        "a" = Tp::Dialect("spirv.coopmatrix"),
        "b" = Tp::Dialect("spirv.coopmatrix"),
        "c" = Tp::Dialect("spirv.coopmatrix"),
        "result" = Tp::Dialect("spirv.coopmatrix")
    ),
    matches("all of {c, result} have same type" = Same(
        What::Type,
        &[
            "c",
            "result"
        ]
    )),
    verifier
)]
pub struct KHRCooperativeMatrixMulAddOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(result)]
    pub c: ValueId,
    #[attr(dialect = "spirv.cooperative_matrix_operands_khr")]
    pub matrix_operands: Option<Attribute<'a>>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for KHRCooperativeMatrixMulAddOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len() && __outputs.len() == v.ssa().results(op).len();
            let (ins, outs) = (&__inputs, &__outputs);
            if typed {
                // `!spirv.coopmatrix<RxCxT, scope, use>`: rows, columns, element, scope, use
                let coop = |t: &Type<'_>| -> Option<(String, String, String, String, String)> {
                    let text = t.to_string();
                    let b = text.trim().strip_prefix("!spirv.coopmatrix<")?.strip_suffix('>')?;
                    let mut ps = b.split(',').map(str::trim);
                    let (shape, scope, usage) = (ps.next()?, ps.next()?, ps.next()?);
                    let mut d = shape.splitn(3, 'x');
                    Some((String::from(d.next()?), String::from(d.next()?), String::from(d.next()?), String::from(scope), String::from(usage)))
                };
                let [a, b, c] = ins.as_slice() else { return Ok(()) };
                let (Some(a), Some(b), Some(c)) = (coop(a), coop(b), coop(c)) else { return Ok(()) };
                for (i, (m, want)) in [(&a, "MatrixA"), (&b, "MatrixB"), (&c, "MatrixAcc")].into_iter().enumerate() {
                    if m.4 != want {
                        return Err(alloc::format!("operand #{i} must be of use '{want}'"));
                    }
                }
                if a.3 != b.3 || a.3 != c.3 {
                    return Err("matrix scope mismatch".into());
                }
                if a.0 != c.0 {
                    return Err("matrix size mismatch on dimension 'M'".into());
                }
                if b.1 != c.1 {
                    return Err("matrix size mismatch on dimension 'N'".into());
                }
                if a.1 != b.0 {
                    return Err("matrix size mismatch on dimension 'K'".into());
                }
                if crate::Op::prop(self, "matrix_operands").as_ref().is_some() && [&a.2, &b.2, &c.2].iter().any(|e| !e.starts_with('i') && !e.starts_with("si") && !e.starts_with("ui")) {
                    return Err("Matrix Operands require all matrix element types to be Integer Types".into());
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
        reject_verify khr_cooperativematrixmuladd_reject_verify_0 {
            input: r#"spirv.func @cooperative_matrix_muladd(%a : !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>,
                                      %b : !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>,
                                      %c : !spirv.coopmatrix<8x4xi32, Subgroup, MatrixB>) "None" {
  %r = spirv.KHR.CooperativeMatrixMulAdd %a, %b, %c :
        !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>,
        !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB> ->
          !spirv.coopmatrix<8x4xi32, Subgroup, MatrixB>
  spirv.Return
}
"#,
            error: r#"'spirv.KHR.CooperativeMatrixMulAdd' op operand #2 must be of use 'MatrixAcc'"#,
        }
        reject_verify khr_cooperativematrixmuladd_reject_verify_1 {
            input: r#"spirv.func @cooperative_matrix_muladd(%a : !spirv.coopmatrix<8x16xi32, Subgroup, MatrixB>,
                                      %b : !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>,
                                      %c : !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>) "None" {
  %r = spirv.KHR.CooperativeMatrixMulAdd %a, %b, %c :
        !spirv.coopmatrix<8x16xi32, Subgroup, MatrixB>,
        !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB> ->
          !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
  spirv.Return
}
"#,
            error: r#"'spirv.KHR.CooperativeMatrixMulAdd' op operand #0 must be of use 'MatrixA'"#,
        }
        accept khr_cooperativematrixmuladd_cover_0 {
            input: r#"spirv.func @cooperative_matrix_muladd(%a : !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>,
                                      %b : !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>,
                                      %c : !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>) "None" {
  %r = spirv.KHR.CooperativeMatrixMulAdd %a, %b, %c :
        !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>,
        !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB> ->
          !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @cooperative_matrix_muladd(%arg0: !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>, %arg2: !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>) "None" {
    %0 = spirv.KHR.CooperativeMatrixMulAdd %arg0, %arg1, %arg2 : !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB> -> !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>, !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>) -> (), sym_name = "cooperative_matrix_muladd"}> ({
  ^bb0(%arg0: !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>, %arg2: !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>):
    %0 = "spirv.KHR.CooperativeMatrixMulAdd"(%arg0, %arg1, %arg2) : (!spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>, !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>) -> !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept khr_cooperativematrixmuladd_cover_1 {
            input: r#"spirv.func @cooperative_matrix_muladd_matrix_operands(%a : !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>,
                                                      %b : !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>,
                                                      %c : !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>) "None" {
  %p = spirv.KHR.CooperativeMatrixMulAdd %a, %b, %c, <AccSat> :
        !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>,
        !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB> ->
          !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
  %q = spirv.KHR.CooperativeMatrixMulAdd %a, %b, %c, <ASigned | BSigned> :
        !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>,
        !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB> ->
          !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
  %r = spirv.KHR.CooperativeMatrixMulAdd %a, %b, %c, <ASigned | BSigned | AccSat> :
        !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>,
        !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB> ->
          !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @cooperative_matrix_muladd_matrix_operands(%arg0: !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>, %arg2: !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>) "None" {
    %0 = spirv.KHR.CooperativeMatrixMulAdd %arg0, %arg1, %arg2, <AccSat> : !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB> -> !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
    %1 = spirv.KHR.CooperativeMatrixMulAdd %arg0, %arg1, %arg2, <ASigned|BSigned> : !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB> -> !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
    %2 = spirv.KHR.CooperativeMatrixMulAdd %arg0, %arg1, %arg2, <ASigned|BSigned|AccSat> : !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB> -> !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>, !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>) -> (), sym_name = "cooperative_matrix_muladd_matrix_operands"}> ({
  ^bb0(%arg0: !spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, %arg1: !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>, %arg2: !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>):
    %0 = "spirv.KHR.CooperativeMatrixMulAdd"(%arg0, %arg1, %arg2) <{matrix_operands = #spirv.cooperative_matrix_operands_khr<AccSat>}> : (!spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>, !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>) -> !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
    %1 = "spirv.KHR.CooperativeMatrixMulAdd"(%arg0, %arg1, %arg2) <{matrix_operands = #spirv.cooperative_matrix_operands_khr<ASigned|BSigned>}> : (!spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>, !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>) -> !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
    %2 = "spirv.KHR.CooperativeMatrixMulAdd"(%arg0, %arg1, %arg2) <{matrix_operands = #spirv.cooperative_matrix_operands_khr<ASigned|BSigned|AccSat>}> : (!spirv.coopmatrix<8x16xi32, Subgroup, MatrixA>, !spirv.coopmatrix<16x4xi32, Subgroup, MatrixB>, !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>) -> !spirv.coopmatrix<8x4xi32, Subgroup, MatrixAcc>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
