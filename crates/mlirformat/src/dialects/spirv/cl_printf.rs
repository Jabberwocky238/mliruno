#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.printf`: The printf extended instruction writes output to an implementation-     defined stream such as stdout under control of the string pointed to by     format that specifies how subsequent arguments are converted for output.
///
/// printf returns 0 if it was executed successfully and -1 otherwise.
///
/// Result Type must be i32.
///
/// Format must be a pointer(constant) to i8. If there are insufficient
/// arguments for the format, the behavior is undefined. If the format
/// is exhausted while arguments remain, the excess arguments are evaluated
/// (as always) but are otherwise ignored. The printf instruction returns
/// when the end of the format string is encountered.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.CL.printf %fmt %1, %2  : !spirv.ptr<i8, UniformConstant>, i32, i32 -> i32
/// ```
#[mlir::op(
    "spirv.CL.printf",
    format = "$format ($arguments^)? attr-dict `:` type($format) (`,` type($arguments)^)? `->` type($result)",
    results(result),
    kinds(results = [K::Integer]),
    types(
        "format" = Tp::Dialect("spirv.ptr"),
        "arguments" = Tp::Or(&[
            Tp::NoneType,
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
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
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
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
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    ),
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
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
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
            Tp::Dialect("spirv.ptr"),
            Tp::Dialect("spirv.array"),
            Tp::Dialect("spirv.rtarray"),
            Tp::Dialect("spirv.struct"),
            Tp::Dialect("spirv.coopmatrix"),
            Tp::Dialect("spirv.matrix"),
            Tp::Dialect("spirv.sampled_image"),
            Tp::Dialect("spirv.sampler"),
            Tp::Dialect("spirv.image"),
            Tp::Dialect("spirv.arm.tensor"),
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
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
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
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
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
            )
        ])
    )
)]
pub struct CLPrintfOp<'a> {
    #[slot(format_ty)]
    pub format: ValueId,
    #[slot(arguments_ty)]
    pub arguments: Vec<ValueId>,
    pub format_ty: Type<'a>,
    pub arguments_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cl_printf_accept_0 {
            input: r#"func.func @printf(%fmt : !spirv.ptr<i8, UniformConstant>, %arg1 : i32, %arg2 : i32) -> i32 {
  %0 = spirv.CL.printf %fmt %arg1, %arg2 : !spirv.ptr<i8, UniformConstant>, i32, i32 -> i32
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @printf(%arg0: !spirv.ptr<i8, UniformConstant>, %arg1: i32, %arg2: i32) -> i32 {
    %0 = spirv.CL.printf %arg0 %arg1, %arg2 : !spirv.ptr<i8, UniformConstant>, i32, i32 -> i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<i8, UniformConstant>, i32, i32) -> i32, sym_name = "printf"}> ({
  ^bb0(%arg0: !spirv.ptr<i8, UniformConstant>, %arg1: i32, %arg2: i32):
    %0 = "spirv.CL.printf"(%arg0, %arg1, %arg2) : (!spirv.ptr<i8, UniformConstant>, i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cl_printf_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<i8, UniformConstant>, i32, i32) -> i32, sym_name = "printf"}> ({
  ^bb0(%arg0: !spirv.ptr<i8, UniformConstant>, %arg1: i32, %arg2: i32):
    %0 = "spirv.CL.printf"(%arg0) : (!spirv.ptr<i8, UniformConstant>) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @printf(%arg0: !spirv.ptr<i8, UniformConstant>, %arg1: i32, %arg2: i32) -> i32 {
    %0 = spirv.CL.printf %arg0 : !spirv.ptr<i8, UniformConstant> -> i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<i8, UniformConstant>, i32, i32) -> i32, sym_name = "printf"}> ({
  ^bb0(%arg0: !spirv.ptr<i8, UniformConstant>, %arg1: i32, %arg2: i32):
    %0 = "spirv.CL.printf"(%arg0) : (!spirv.ptr<i8, UniformConstant>) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
