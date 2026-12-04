#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "arm_sve.intr.add",
    results(res),
    kinds(operands = [
        K::Vector,
        K::Vector,
        K::Vector
    ])
)]
pub struct ScalableMaskedAddIIntrOp<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand2_ty)]
    pub operand2: ValueId,
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Type<'a>,
    pub operand2_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_add_upstream {
            input: r#"llvm.func @arm_sve_abs_diff(%arg0: vector<[4]xi32>,
                            %arg1: vector<[4]xi32>)
                            -> vector<[4]xi32> {
  %0 = llvm.sub %arg0, %arg0  : vector<[4]xi32>
  %1 = llvm.icmp "sge" %arg0, %arg1 : vector<[4]xi32>
  %2 = llvm.icmp "slt" %arg0, %arg1 : vector<[4]xi32>
  %3 = "arm_sve.intr.sub"(%1, %arg0, %arg1) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %4 = "arm_sve.intr.sub"(%2, %arg1, %arg0) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %5 = "arm_sve.intr.add"(%1, %0, %3) : (vector<[4]xi1>,
                                         vector<[4]xi32>,
                                         vector<[4]xi32>)
                                         -> vector<[4]xi32>
  %6 = "arm_sve.intr.add"(%2, %5, %4) : (vector<[4]xi1>,
                                         vector<[4]xi32>,
                                         vector<[4]xi32>)
                                         -> vector<[4]xi32>
  llvm.return %6 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  llvm.func @arm_sve_abs_diff(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = llvm.sub %arg0, %arg0 : vector<[4]xi32>
    %1 = llvm.icmp "sge" %arg0, %arg1 : vector<[4]xi32>
    %2 = llvm.icmp "slt" %arg0, %arg1 : vector<[4]xi32>
    %3 = "arm_sve.intr.sub"(%1, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.intr.sub"(%2, %arg1, %arg0) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.add"(%1, %0, %3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %6 = "arm_sve.intr.add"(%2, %5, %4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    llvm.return %6 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[4]xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_abs_diff", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>):
    %0 = "llvm.sub"(%arg0, %arg0) <{overflowFlags = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %1 = "llvm.icmp"(%arg0, %arg1) <{predicate = 5 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    %2 = "llvm.icmp"(%arg0, %arg1) <{predicate = 2 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    %3 = "arm_sve.intr.sub"(%1, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.intr.sub"(%2, %arg1, %arg0) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.add"(%1, %0, %3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %6 = "arm_sve.intr.add"(%2, %5, %4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "llvm.return"(%6) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
