#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.IMul`: Integer multiplication of Operand 1 and Operand 2.
///
/// Result Type must be a scalar or vector of integer type.
///
/// The type of Operand 1 and Operand 2  must be a scalar or vector of
/// integer type.  They must have the same number of components as Result
/// Type. They must have the same component width as Result Type.
///
/// The resulting value will equal the low-order N bits of the correct
/// result R, where N is the component width and R is computed with enough
/// precision to avoid overflow and underflow.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.IMul %0, %1 : i32
/// %5 = spirv.IMul %2, %3 : vector<4xi32>
///
/// ```
#[mlir::op(
    "spirv.IMul",
    format = "$operand1 `,` $operand2 attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative,
        UsableInSpecConstantOp
    ),
    effects(),
    types(
        "operand1" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    )
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::Dialect("spirv.coopmatrix")
        ]),
        "operand2" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    )
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::Dialect("spirv.coopmatrix")
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    )
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::Dialect("spirv.coopmatrix")
        ])
    ),
    matches("all of {operand1, operand2, result} have same type" = Same(
        What::Type,
        &[
            "operand1",
            "operand2",
            "result"
        ]
    ))
)]
pub struct IMulOp<'a> {
    #[slot(result)]
    pub operand1: ValueId,
    #[slot(result)]
    pub operand2: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept imul_accept_0 {
            input: r#"func.func @imul_scalar(%arg: i32) -> i32 {
  %0 = spirv.IMul %arg, %arg : i32
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @imul_scalar(%arg0: i32) -> i32 {
    %0 = spirv.IMul %arg0, %arg0 : i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "imul_scalar"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.IMul"(%arg0, %arg0) : (i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept imul_accept_1 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {

  spirv.SpecConstant @sc_i32_1 = 1 : i32

  spirv.func @use_composite() -> (i32) "None" {




    %0 = spirv.mlir.referenceof @sc_i32_1 : i32
    %1 = spirv.Constant 0 : i32
    %2 = spirv.SpecConstantOperation wraps "spirv.ISub"(%0, %1) : (i32, i32) -> i32

    %3 = spirv.SpecConstantOperation wraps "spirv.IMul"(%2, %2) : (i32, i32) -> i32

    spirv.ReturnValue %3 : i32
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.SpecConstant @sc_i32_1 = 1 : i32
    spirv.func @use_composite() -> i32 "None" {
      %0 = spirv.mlir.referenceof @sc_i32_1 : i32
      %cst0_i32 = spirv.Constant 0 : i32
      %1 = spirv.SpecConstantOperation wraps "spirv.ISub"(%0, %cst0_i32) : (i32, i32) -> i32
      %2 = spirv.SpecConstantOperation wraps "spirv.IMul"(%1, %1) : (i32, i32) -> i32
      spirv.ReturnValue %2 : i32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.SpecConstant"() <{default_value = 1 : i32, sym_name = "sc_i32_1"}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i32, sym_name = "use_composite"}> ({
      %0 = "spirv.mlir.referenceof"() <{spec_const = @sc_i32_1}> : () -> i32
      %1 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %2 = "spirv.SpecConstantOperation"() ({
        %5 = "spirv.ISub"(%0, %1) : (i32, i32) -> i32
        "spirv.mlir.yield"(%5) : (i32) -> ()
      }) : () -> i32
      %3 = "spirv.SpecConstantOperation"() ({
        %4 = "spirv.IMul"(%2, %2) : (i32, i32) -> i32
        "spirv.mlir.yield"(%4) : (i32) -> ()
      }) : () -> i32
      "spirv.ReturnValue"(%3) : (i32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept imul_accept_2 {
            input: r#"func.func @imul_zero_one(%arg0: i32) -> (i32, i32) {
  %zero = spirv.Constant 0 : i32
  %one = spirv.Constant 1: i32
  %0 = spirv.IMul %arg0, %zero : i32
  %1 = spirv.IMul %one, %arg0 : i32
  return %0, %1: i32, i32
}

func.func @const_fold_scalar_imul_normal() -> (i32, i32, i32) {
  %c5 = spirv.Constant 5 : i32
  %cn8 = spirv.Constant -8 : i32
  %c7 = spirv.Constant 7 : i32

  %0 = spirv.IMul %c7, %c5 : i32
  %1 = spirv.IMul %c5, %cn8 : i32
  %2 = spirv.IMul %cn8, %c7 : i32
  return %0, %1, %2: i32, i32, i32
}

func.func @const_fold_scalar_imul_flow() -> (i32, i32, i32) {
  %c1 = spirv.Constant 2 : i32
  %c2 = spirv.Constant 4 : i32
  %c3 = spirv.Constant 4294967295 : i32  // 2^32 - 1 : 0xffff ffff
  %c4 = spirv.Constant 2147483647 : i32  // 2^31 - 1 : 0x7fff ffff


  %0 = spirv.IMul %c1, %c3 : i32
  %1 = spirv.IMul %c1, %c4 : i32
  %2 = spirv.IMul %c4, %c2 : i32
  return %0, %1, %2: i32, i32, i32
}


func.func @const_fold_vector_imul() -> vector<3xi32> {
  %vc1 = spirv.Constant dense<[42, -55, 127]> : vector<3xi32>
  %vc2 = spirv.Constant dense<[-3, -15, 28]> : vector<3xi32>

  %0 = spirv.IMul %vc1, %vc2 : vector<3xi32>
  return %0: vector<3xi32>
}
"#,
            custom: r#"module {
  func.func @imul_zero_one(%arg0: i32) -> (i32, i32) {
    %cst0_i32 = spirv.Constant 0 : i32
    %cst1_i32 = spirv.Constant 1 : i32
    %0 = spirv.IMul %arg0, %cst0_i32 : i32
    %1 = spirv.IMul %cst1_i32, %arg0 : i32
    return %0, %1 : i32, i32
  }
  func.func @const_fold_scalar_imul_normal() -> (i32, i32, i32) {
    %cst5_i32 = spirv.Constant 5 : i32
    %cst-8_i32 = spirv.Constant -8 : i32
    %cst7_i32 = spirv.Constant 7 : i32
    %0 = spirv.IMul %cst7_i32, %cst5_i32 : i32
    %1 = spirv.IMul %cst5_i32, %cst-8_i32 : i32
    %2 = spirv.IMul %cst-8_i32, %cst7_i32 : i32
    return %0, %1, %2 : i32, i32, i32
  }
  func.func @const_fold_scalar_imul_flow() -> (i32, i32, i32) {
    %cst2_i32 = spirv.Constant 2 : i32
    %cst4_i32 = spirv.Constant 4 : i32
    %cst-1_i32 = spirv.Constant -1 : i32
    %cst2147483647_i32 = spirv.Constant 2147483647 : i32
    %0 = spirv.IMul %cst2_i32, %cst-1_i32 : i32
    %1 = spirv.IMul %cst2_i32, %cst2147483647_i32 : i32
    %2 = spirv.IMul %cst2147483647_i32, %cst4_i32 : i32
    return %0, %1, %2 : i32, i32, i32
  }
  func.func @const_fold_vector_imul() -> vector<3xi32> {
    %cst_vec_3xi32 = spirv.Constant dense<[42, -55, 127]> : vector<3xi32>
    %cst_vec_3xi32_0 = spirv.Constant dense<[-3, -15, 28]> : vector<3xi32>
    %0 = spirv.IMul %cst_vec_3xi32, %cst_vec_3xi32_0 : vector<3xi32>
    return %0 : vector<3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (i32, i32), sym_name = "imul_zero_one"}> ({
  ^bb0(%arg0: i32):
    %16 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %17 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %18 = "spirv.IMul"(%arg0, %16) : (i32, i32) -> i32
    %19 = "spirv.IMul"(%17, %arg0) : (i32, i32) -> i32
    "func.return"(%18, %19) : (i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i32, i32, i32), sym_name = "const_fold_scalar_imul_normal"}> ({
    %10 = "spirv.Constant"() <{value = 5 : i32}> : () -> i32
    %11 = "spirv.Constant"() <{value = -8 : i32}> : () -> i32
    %12 = "spirv.Constant"() <{value = 7 : i32}> : () -> i32
    %13 = "spirv.IMul"(%12, %10) : (i32, i32) -> i32
    %14 = "spirv.IMul"(%10, %11) : (i32, i32) -> i32
    %15 = "spirv.IMul"(%11, %12) : (i32, i32) -> i32
    "func.return"(%13, %14, %15) : (i32, i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i32, i32, i32), sym_name = "const_fold_scalar_imul_flow"}> ({
    %3 = "spirv.Constant"() <{value = 2 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = 4 : i32}> : () -> i32
    %5 = "spirv.Constant"() <{value = -1 : i32}> : () -> i32
    %6 = "spirv.Constant"() <{value = 2147483647 : i32}> : () -> i32
    %7 = "spirv.IMul"(%3, %5) : (i32, i32) -> i32
    %8 = "spirv.IMul"(%3, %6) : (i32, i32) -> i32
    %9 = "spirv.IMul"(%6, %4) : (i32, i32) -> i32
    "func.return"(%7, %8, %9) : (i32, i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi32>, sym_name = "const_fold_vector_imul"}> ({
    %0 = "spirv.Constant"() <{value = dense<[42, -55, 127]> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "spirv.Constant"() <{value = dense<[-3, -15, 28]> : vector<3xi32>}> : () -> vector<3xi32>
    %2 = "spirv.IMul"(%0, %1) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "func.return"(%2) : (vector<3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
