#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.FindILsb`: Integer least-significant bit
///
/// Results in the bit number of the least-significant 1-bit in the binary
/// representation of Value. If Value is 0, the result is -1.
///
/// Result Type and the type of Value must both be integer scalar or
/// integer vector types. Result Type and operand types must have the
/// same number of components with the same component width. Results are
/// computed per component.
#[mlir::op(
    "spirv.GL.FindILsb",
    format = "$operand `:` type($operand) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    types(
        "operand" = Tp::Or(&[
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
            ])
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
            ])
        ])
    )
)]
pub struct GLFindILsbOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_findilsb_accept_0 {
            input: r#"func.func @findimsb_scalar_i32(%arg0 : i32) -> () {
  %2 = spirv.GL.FindILsb %arg0 : i32
  return
}

func.func @findimsb_vector_i32(%arg0 : vector<3xi32>) -> () {
  %2 = spirv.GL.FindILsb %arg0 : vector<3xi32>
  return
}

func.func @findimsb_scalar_i16(%arg0 : i16) -> () {
  %2 = spirv.GL.FindILsb %arg0 : i16
  return
}

func.func @findimsb_vector_i64(%arg0 : vector<3xi64>) -> () {
  %2 = spirv.GL.FindILsb %arg0 : vector<3xi64>
  return
}
"#,
            custom: r#"module {
  func.func @findimsb_scalar_i32(%arg0: i32) {
    %0 = spirv.GL.FindILsb %arg0 : i32
    return
  }
  func.func @findimsb_vector_i32(%arg0: vector<3xi32>) {
    %0 = spirv.GL.FindILsb %arg0 : vector<3xi32>
    return
  }
  func.func @findimsb_scalar_i16(%arg0: i16) {
    %0 = spirv.GL.FindILsb %arg0 : i16
    return
  }
  func.func @findimsb_vector_i64(%arg0: vector<3xi64>) {
    %0 = spirv.GL.FindILsb %arg0 : vector<3xi64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "findimsb_scalar_i32"}> ({
  ^bb0(%arg3: i32):
    %3 = "spirv.GL.FindILsb"(%arg3) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi32>) -> (), sym_name = "findimsb_vector_i32"}> ({
  ^bb0(%arg2: vector<3xi32>):
    %2 = "spirv.GL.FindILsb"(%arg2) : (vector<3xi32>) -> vector<3xi32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i16) -> (), sym_name = "findimsb_scalar_i16"}> ({
  ^bb0(%arg1: i16):
    %1 = "spirv.GL.FindILsb"(%arg1) : (i16) -> i16
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>) -> (), sym_name = "findimsb_vector_i64"}> ({
  ^bb0(%arg0: vector<3xi64>):
    %0 = "spirv.GL.FindILsb"(%arg0) : (vector<3xi64>) -> vector<3xi64>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_findilsb_reject_verify_1 {
            input: r#"func.func @findimsb_error_scalar_float(%arg0 : f32) -> () {
  %2 = spirv.GL.FindILsb %arg0 : f32
  return
}
"#,
            error: r#"'spirv.GL.FindILsb' op operand #0 must be 8/16/32/64-bit integer or fixed-length vector of 8/16/32/64-bit integer values of length 2/3/4/8/16 of ranks 1, but got 'f32'"#,
        }
    }
}
