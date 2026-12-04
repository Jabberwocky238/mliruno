#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.get.active.lane.mask",
    format = "$base `,` $n attr-dict `:` type($base) `,` type($n) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Integer,
        K::Integer
    ]),
    types(
        "base" = Tp::Int(
            None,
            Some(Sign::Signless)
        ),
        "n" = Tp::Int(
            None,
            Some(Sign::Signless)
        )
    )
)]
pub struct GetActiveLaneMaskOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(n_ty)]
    pub n: ValueId,
    pub base_ty: Type<'a>,
    pub n_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_get_active_lane_mask_written {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "llvm.intr.get.active.lane.mask"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = llvm.intr.get.active.lane.mask %arg0, %arg1 : i32, i32 to i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "llvm.intr.get.active.lane.mask"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
