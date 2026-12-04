#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.vp.select",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Vector,
        K::Vector,
        K::Vector,
        K::Integer
    ]),
    types(
        "cond" = Tp::Elem(&Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )),
        "evl" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct VPSelectMinOp<'a> {
    #[slot(cond_ty)]
    pub cond: ValueId,
    #[slot(true_val_ty)]
    pub true_val: ValueId,
    #[slot(false_val_ty)]
    pub false_val: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub cond_ty: Type<'a>,
    pub true_val_ty: Type<'a>,
    pub false_val_ty: Type<'a>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_vp_select_hand {
            input: r#"llvm.func @f(%i: i32, %f: f32, %A: vector<8xi32>, %B: vector<8xi32>, %F: vector<8xf32>, %G: vector<8xf32>, %mask: vector<8xi1>, %evl: i32) {
  %r = "llvm.intr.vp.select"(%mask, %A, %B, %evl) : (vector<8xi1>, vector<8xi32>, vector<8xi32>, i32) -> vector<8xi32>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @f(%arg0: i32, %arg1: f32, %arg2: vector<8xi32>, %arg3: vector<8xi32>, %arg4: vector<8xf32>, %arg5: vector<8xf32>, %arg6: vector<8xi1>, %arg7: i32) {
    %0 = "llvm.intr.vp.select"(%arg6, %arg2, %arg3, %arg7) : (vector<8xi1>, vector<8xi32>, vector<8xi32>, i32) -> vector<8xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, f32, vector<8xi32>, vector<8xi32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: f32, %arg2: vector<8xi32>, %arg3: vector<8xi32>, %arg4: vector<8xf32>, %arg5: vector<8xf32>, %arg6: vector<8xi1>, %arg7: i32):
    %0 = "llvm.intr.vp.select"(%arg6, %arg2, %arg3, %arg7) : (vector<8xi1>, vector<8xi32>, vector<8xi32>, i32) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
