#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.UMin`: Return minimum of two unsigned integer operands
///
/// Result is y if y < x; otherwise result is x, where x and y are interpreted
/// as unsigned integers.
///
/// Result Type and the type of x and y must both be integer scalar or integer
/// vector types. Result Type and operand types must have the same number of
/// components with the same component width. Results are computed per
/// component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.UMin %0, %1 : i32
/// %3 = spirv.GL.UMin %0, %1 : vector<3xi16>
/// ```
#[mlir::op(
    "spirv.GL.UMin",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    types(
        "lhs" = Tp::Or(&[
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
        "rhs" = Tp::Or(&[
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
pub struct GLUMinOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_umin_accept_0 {
            input: r#"func.func @fmaxmin(%arg0 : f32, %arg1 : f32) {
  %1 = spirv.GL.FMax %arg0, %arg1 : f32
  %2 = spirv.GL.FMin %arg0, %arg1 : f32
  return
}

func.func @fmaxminvec(%arg0 : vector<3xf16>, %arg1 : vector<3xf16>) {
  %1 = spirv.GL.FMax %arg0, %arg1 : vector<3xf16>
  %2 = spirv.GL.FMin %arg0, %arg1 : vector<3xf16>
  return
}

func.func @fmaxminf64(%arg0 : f64, %arg1 : f64) {
  %1 = spirv.GL.FMax %arg0, %arg1 : f64
  %2 = spirv.GL.FMin %arg0, %arg1 : f64
  return
}

func.func @iminmax(%arg0: i32, %arg1: i32) {
  %1 = spirv.GL.SMax %arg0, %arg1 : i32
  %2 = spirv.GL.UMax %arg0, %arg1 : i32
  %3 = spirv.GL.SMin %arg0, %arg1 : i32
  %4 = spirv.GL.UMin %arg0, %arg1 : i32
  return
}
"#,
            custom: r#"module {
  func.func @fmaxmin(%arg0: f32, %arg1: f32) {
    %0 = spirv.GL.FMax %arg0, %arg1 : f32
    %1 = spirv.GL.FMin %arg0, %arg1 : f32
    return
  }
  func.func @fmaxminvec(%arg0: vector<3xf16>, %arg1: vector<3xf16>) {
    %0 = spirv.GL.FMax %arg0, %arg1 : vector<3xf16>
    %1 = spirv.GL.FMin %arg0, %arg1 : vector<3xf16>
    return
  }
  func.func @fmaxminf64(%arg0: f64, %arg1: f64) {
    %0 = spirv.GL.FMax %arg0, %arg1 : f64
    %1 = spirv.GL.FMin %arg0, %arg1 : f64
    return
  }
  func.func @iminmax(%arg0: i32, %arg1: i32) {
    %0 = spirv.GL.SMax %arg0, %arg1 : i32
    %1 = spirv.GL.UMax %arg0, %arg1 : i32
    %2 = spirv.GL.SMin %arg0, %arg1 : i32
    %3 = spirv.GL.UMin %arg0, %arg1 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "fmaxmin"}> ({
  ^bb0(%arg6: f32, %arg7: f32):
    %8 = "spirv.GL.FMax"(%arg6, %arg7) : (f32, f32) -> f32
    %9 = "spirv.GL.FMin"(%arg6, %arg7) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf16>, vector<3xf16>) -> (), sym_name = "fmaxminvec"}> ({
  ^bb0(%arg4: vector<3xf16>, %arg5: vector<3xf16>):
    %6 = "spirv.GL.FMax"(%arg4, %arg5) : (vector<3xf16>, vector<3xf16>) -> vector<3xf16>
    %7 = "spirv.GL.FMin"(%arg4, %arg5) : (vector<3xf16>, vector<3xf16>) -> vector<3xf16>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f64, f64) -> (), sym_name = "fmaxminf64"}> ({
  ^bb0(%arg2: f64, %arg3: f64):
    %4 = "spirv.GL.FMax"(%arg2, %arg3) : (f64, f64) -> f64
    %5 = "spirv.GL.FMin"(%arg2, %arg3) : (f64, f64) -> f64
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "iminmax"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "spirv.GL.SMax"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "spirv.GL.UMax"(%arg0, %arg1) : (i32, i32) -> i32
    %2 = "spirv.GL.SMin"(%arg0, %arg1) : (i32, i32) -> i32
    %3 = "spirv.GL.UMin"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
