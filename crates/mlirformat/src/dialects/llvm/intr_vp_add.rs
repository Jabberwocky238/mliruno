#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.vp.add",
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
        "lhs" = Tp::Elem(&Tp::Int(
            None,
            Some(Sign::Signless)
        )),
        "rhs" = Tp::Elem(&Tp::Int(
            None,
            Some(Sign::Signless)
        )),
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
pub struct VPAddOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_vp_add_accept_0 {
            input: r#"memref.global "private" @gv_i32 : memref<20xi32> =
    dense<[0, 1, 2, 3, 4, 5, 6, 7, 8, 9,
           10, 11, 12, 13, 14, 15, 16, 17, 18, 19]>

func.func @entry() -> i32 {
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %mem_i32 = memref.get_global @gv_i32 : memref<20xi32>
  %vec1 = vector.load %mem_i32[%c0] : memref<20xi32>, vector<8xi32>
  %vec2 = vector.load %mem_i32[%c10] : memref<20xi32>, vector<8xi32>
  %mask = arith.constant dense<[1, 0, 1, 0, 1, 0, 1, 0]> : vector<8xi1>
  %evl = arith.constant 4 : i32

  %res = "llvm.intr.vp.add" (%vec1, %vec2, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  vector.print %res : vector<8xi32>

  %ret = arith.constant 0 : i32
  return %ret : i32
}
"#,
            custom: r#"module {
  memref.global "private" @gv_i32 : memref<20xi32> = dense<[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19]>
  func.func @entry() -> i32 {
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %0 = memref.get_global @gv_i32 : memref<20xi32>
    %1 = vector.load %0[%c0] : memref<20xi32>, vector<8xi32>
    %2 = vector.load %0[%c10] : memref<20xi32>, vector<8xi32>
    %cst = arith.constant dense<[true, false, true, false, true, false, true, false]> : vector<8xi1>
    %c4_i32 = arith.constant 4 : i32
    %3 = "llvm.intr.vp.add"(%1, %2, %cst, %c4_i32) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    vector.print %3 : vector<8xi32>
    %c0_i32 = arith.constant 0 : i32
    return %c0_i32 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{initial_value = dense<[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19]> : tensor<20xi32>, sym_name = "gv_i32", sym_visibility = "private", type = memref<20xi32>}> : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "memref.get_global"() <{name = @gv_i32}> : () -> memref<20xi32>
    %3 = "vector.load"(%2, %0) : (memref<20xi32>, index) -> vector<8xi32>
    %4 = "vector.load"(%2, %1) : (memref<20xi32>, index) -> vector<8xi32>
    %5 = "arith.constant"() <{value = dense<[true, false, true, false, true, false, true, false]> : vector<8xi1>}> : () -> vector<8xi1>
    %6 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %7 = "llvm.intr.vp.add"(%3, %4, %5, %6) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    "vector.print"(%7) <{punctuation = #vector.punctuation<newline>}> : (vector<8xi32>) -> ()
    %8 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "func.return"(%8) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
