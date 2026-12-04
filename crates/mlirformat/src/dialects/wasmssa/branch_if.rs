#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.branch_if`: Jump to target level if condition has non-zero value
///
/// Jump to target level if the condition is has a non-zero value.
///
/// Example:
///
/// ```mlir
/// wasmssa.branch_if %a to level 0 with args(%b : i32) else ^bb1
/// ```
#[mlir::op(
    "wasmssa.branch_if",
    format = "$condition `to` `level` $exitLevel (`with` `args` `(`$inputs^ `:` type($inputs)`)`)? `else` $elseSuccessor attr-dict",
    traits(IsTerminator),
    ods("exitLevel" = C::Int {
        width: 32,
        sign: Sign::Unsigned,
        min: None,
        cases: None
    }),
    types(
        "condition" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "inputs" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Int(
                Some(128),
                Some(Sign::Signless)
            ),
            Tp::Dialect("wasmssa.funcref"),
            Tp::Dialect("wasmssa.externref")
        ])
    )
)]
pub struct BranchIfOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[attr(name = "exitLevel", int = "ui32")]
    pub exit_level: Attribute<'a>,
    #[successor(name = "elseSuccessor")]
    pub else_successor: BlockId,
    #[dtype(is = i32)]
    pub condition_ty: Type<'a>,
    pub inputs_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept branch_if_hand {
            input: r#"wasmssa.func @f(%x: !wasmssa<local ref to i32>) -> i32 {
  wasmssa.block : {
    %c = wasmssa.const 1 : i32
    wasmssa.branch_if %c to level 0 else ^bb1
  ^bb1:
    wasmssa.block_return
  }> ^bb1
^bb1:
  %r = wasmssa.const 2 : i32
  wasmssa.return %r : i32
}
"#,
            custom: r#"module {
  wasmssa.func @f(%arg0: !wasmssa<local ref to i32>) -> i32 {
    wasmssa.block : {
      %1 = wasmssa.const 1 : i32
      wasmssa.branch_if %1 to level 0 else ^bb1
    ^bb1:  // pred: ^bb0
      wasmssa.block_return
    }> ^bb1
  ^bb1:  // pred: ^bb0
    %0 = wasmssa.const 2 : i32
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i32) -> i32, sym_name = "f"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    "wasmssa.block"()[^bb1] ({
      %1 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
      "wasmssa.branch_if"(%1)[^bb1] <{exitLevel = 0 : ui32}> : (i32) -> ()
    ^bb1:  // pred: ^bb0
      "wasmssa.block_return"() : () -> ()
    }) : () -> ()
  ^bb1:  // pred: ^bb0
    %0 = "wasmssa.const"() <{value = 2 : i32}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept branch_if_variant6_hand_cover_0 {
            input: r#"wasmssa.func @f() -> i32 {
  wasmssa.block : {
    %a = wasmssa.const 1 : i32
    %c = wasmssa.const 2 : i32
    wasmssa.branch_if %c to level 0 with args(%a : i32) else ^bb1
  ^bb1:
    %b = wasmssa.const 3 : i32
    wasmssa.block_return %b : i32
  }> ^bb1
^bb1(%r: i32):
  wasmssa.return %r : i32
}
"#,
            custom: r#"module {
  wasmssa.func @f() -> i32 {
    wasmssa.block : {
      %1 = wasmssa.const 1 : i32
      %2 = wasmssa.const 2 : i32
      wasmssa.branch_if %2 to level 0 with args(%1 : i32) else ^bb1
    ^bb1:  // pred: ^bb0
      %3 = wasmssa.const 3 : i32
      wasmssa.block_return %3 : i32
    }> ^bb1
  ^bb1(%0: i32):  // pred: ^bb0
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i32, sym_name = "f"}> ({
    "wasmssa.block"()[^bb1] ({
      %1 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
      %2 = "wasmssa.const"() <{value = 2 : i32}> : () -> i32
      "wasmssa.branch_if"(%2, %1)[^bb1] <{exitLevel = 0 : ui32}> : (i32, i32) -> ()
    ^bb1:  // pred: ^bb0
      %3 = "wasmssa.const"() <{value = 3 : i32}> : () -> i32
      "wasmssa.block_return"(%3) : (i32) -> ()
    }) : () -> ()
  ^bb1(%0: i32):  // pred: ^bb0
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
