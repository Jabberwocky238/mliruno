#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Branch`: Unconditional branch to target block.
///
/// This instruction must be the last instruction in a block.
///
/// #### Example:
///
/// ```mlir
/// spirv.Branch ^target
/// spirv.Branch ^target(%0, %1: i32, f32)
/// ```
#[mlir::op(
    "spirv.Branch",
    format = "$target (`(` $targetOperands^ `:` type($targetOperands) `)`)? attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    types("targetOperands" = Tp::Or(&[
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
    ]))
)]
pub struct BranchOp<'a> {
    #[slot(target_operands_ty, name = "targetOperands")]
    pub target_operands: Vec<ValueId>,
    #[successor]
    pub target: BlockId,
    pub target_operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept branch_accept_0 {
            input: r#"func.func @branch() -> () {
  spirv.Branch ^next
^next:
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @branch() {
    spirv.Branch ^bb1
  ^bb1:  // pred: ^bb0
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch"}> ({
    "spirv.Branch"()[^bb1] : () -> ()
  ^bb1:  // pred: ^bb0
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept branch_accept_1 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @unreachable() -> () "None" {
    spirv.Branch ^label
  ^label:
    spirv.Unreachable
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @unreachable() "None" {
      spirv.Branch ^bb1
    ^bb1:  // pred: ^bb0
      spirv.Unreachable
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "unreachable"}> ({
      "spirv.Branch"()[^bb1] : () -> ()
    ^bb1:  // pred: ^bb0
      "spirv.Unreachable"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept branch_accept_2 {
            input: r#"func.func @branch_argument() -> () {
  %zero = spirv.Constant 0 : i32
  spirv.Branch ^next(%zero, %zero: i32, i32)
^next(%arg0: i32, %arg1: i32):
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @branch_argument() {
    %cst0_i32 = spirv.Constant 0 : i32
    spirv.Branch ^bb1(%cst0_i32, %cst0_i32 : i32, i32)
  ^bb1(%0: i32, %1: i32):  // pred: ^bb0
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch_argument"}> ({
    %0 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    "spirv.Branch"(%0, %0)[^bb1] : (i32, i32) -> ()
  ^bb1(%1: i32, %2: i32):  // pred: ^bb0
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify branch_reject_verify_3 {
            input: r#"func.func @wrong_accessor_count() -> () {
  %true = spirv.Constant true
  "spirv.Branch"()[^one, ^two] : () -> ()
^one:
  spirv.Return
^two:
  spirv.Return
}
"#,
            error: r#"'spirv.Branch' op requires 1 successor but found 2"#,
        }
    }
}
