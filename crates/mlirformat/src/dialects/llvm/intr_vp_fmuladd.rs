#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.vp.fmuladd",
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
        K::Vector,
        K::Integer
    ]),
    types(
        "op1" = Tp::Elem(&Tp::AnyFloat),
        "op2" = Tp::Elem(&Tp::AnyFloat),
        "op3" = Tp::Elem(&Tp::AnyFloat),
        "mask" = Tp::Elem(&Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )),
        "evl" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct VPFMulAddOp<'a> {
    #[slot(op1_ty)]
    pub op1: ValueId,
    #[slot(op2_ty)]
    pub op2: ValueId,
    #[slot(op3_ty)]
    pub op3: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub op1_ty: Type<'a>,
    pub op2_ty: Type<'a>,
    pub op3_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_vp_fmuladd_upstream {
            input: r#"llvm.func @vector_predication_intrinsics(%A: vector<8xi32>, %B: vector<8xi32>,
                                         %C: vector<8xf32>, %D: vector<8xf32>,
                                         %E: vector<8xi64>, %F: vector<8xf64>,
                                         %mask: vector<8xi1>, %evl: i32) {
  "llvm.intr.vp.add" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.sub" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.mul" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.sdiv" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.udiv" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.srem" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.urem" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.ashr" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.lshr" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.shl" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.or" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.fsub" (%C, %D, %mask, %evl) :
         (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.fmul" (%C, %D, %mask, %evl) :
         (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.fdiv" (%C, %D, %mask, %evl) :
         (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.frem" (%C, %D, %mask, %evl) :
         (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.fneg" (%C, %mask, %evl) :
         (vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.fma" (%C, %D, %D, %mask, %evl) :
         (vector<8xf32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.fmuladd" (%C, %D, %D, %mask, %evl) :
         (vector<8xf32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.inttoptr" (%E, %mask, %evl) :
         (vector<8xi64>, vector<8xi1>, i32) -> vector<8 x !llvm.ptr>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @vector_predication_intrinsics(%arg0: vector<8xi32>, %arg1: vector<8xi32>, %arg2: vector<8xf32>, %arg3: vector<8xf32>, %arg4: vector<8xi64>, %arg5: vector<8xf64>, %arg6: vector<8xi1>, %arg7: i32) {
    %0 = "llvm.intr.vp.add"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %1 = "llvm.intr.vp.sub"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %2 = "llvm.intr.vp.mul"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %3 = "llvm.intr.vp.sdiv"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %4 = "llvm.intr.vp.udiv"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %5 = "llvm.intr.vp.srem"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %6 = "llvm.intr.vp.urem"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %7 = "llvm.intr.vp.ashr"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %8 = "llvm.intr.vp.lshr"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %9 = "llvm.intr.vp.shl"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %10 = "llvm.intr.vp.or"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %11 = "llvm.intr.vp.fsub"(%arg2, %arg3, %arg6, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %12 = "llvm.intr.vp.fmul"(%arg2, %arg3, %arg6, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %13 = "llvm.intr.vp.fdiv"(%arg2, %arg3, %arg6, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %14 = "llvm.intr.vp.frem"(%arg2, %arg3, %arg6, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %15 = "llvm.intr.vp.fneg"(%arg2, %arg6, %arg7) : (vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %16 = "llvm.intr.vp.fma"(%arg2, %arg3, %arg3, %arg6, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %17 = "llvm.intr.vp.fmuladd"(%arg2, %arg3, %arg3, %arg6, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %18 = "llvm.intr.vp.inttoptr"(%arg4, %arg6, %arg7) : (vector<8xi64>, vector<8xi1>, i32) -> vector<8x!llvm.ptr>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<8xi32>, vector<8xi32>, vector<8xf32>, vector<8xf32>, vector<8xi64>, vector<8xf64>, vector<8xi1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "vector_predication_intrinsics", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xi32>, %arg1: vector<8xi32>, %arg2: vector<8xf32>, %arg3: vector<8xf32>, %arg4: vector<8xi64>, %arg5: vector<8xf64>, %arg6: vector<8xi1>, %arg7: i32):
    %0 = "llvm.intr.vp.add"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %1 = "llvm.intr.vp.sub"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %2 = "llvm.intr.vp.mul"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %3 = "llvm.intr.vp.sdiv"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %4 = "llvm.intr.vp.udiv"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %5 = "llvm.intr.vp.srem"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %6 = "llvm.intr.vp.urem"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %7 = "llvm.intr.vp.ashr"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %8 = "llvm.intr.vp.lshr"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %9 = "llvm.intr.vp.shl"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %10 = "llvm.intr.vp.or"(%arg0, %arg1, %arg6, %arg7) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %11 = "llvm.intr.vp.fsub"(%arg2, %arg3, %arg6, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %12 = "llvm.intr.vp.fmul"(%arg2, %arg3, %arg6, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %13 = "llvm.intr.vp.fdiv"(%arg2, %arg3, %arg6, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %14 = "llvm.intr.vp.frem"(%arg2, %arg3, %arg6, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %15 = "llvm.intr.vp.fneg"(%arg2, %arg6, %arg7) : (vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %16 = "llvm.intr.vp.fma"(%arg2, %arg3, %arg3, %arg6, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %17 = "llvm.intr.vp.fmuladd"(%arg2, %arg3, %arg3, %arg6, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %18 = "llvm.intr.vp.inttoptr"(%arg4, %arg6, %arg7) : (vector<8xi64>, vector<8xi1>, i32) -> vector<8x!llvm.ptr>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
