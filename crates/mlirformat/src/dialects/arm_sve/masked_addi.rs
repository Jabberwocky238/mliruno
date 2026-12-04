#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.masked.addi`: masked addition for scalable vectors of integers
///
/// The `arm_sve.masked.addi` operation takes one scalable vector mask
/// and two scalable vector operands, and perform integer addition on active lanes. Inactive lanes will keep the value of
/// the first operand.
#[mlir::op(
    "arm_sve.masked.addi",
    format = "$mask `,` $src1 `,` $src2 attr-dict `:` type($mask) `,` type($res)",
    results(res),
    traits(IsCommutative),
    kinds(
        operands = [
            K::Vector,
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "mask" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ]),
        "src1" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(16),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Signless)
                )
            ]))
        ]),
        "src2" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(16),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Signless)
                )
            ]))
        ]),
        "res" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(16),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Signless)
                )
            ]))
        ])
    ),
    matches(
        "all of {src1, src2, res} have same type" = Same(
            What::Type,
            &[
                "src1",
                "src2",
                "res"
            ]
        ),
        "mask has i1 element type and same shape as operands" = With(
            "src1",
            "mask",
            Xf::I1Shape
        )
    )
)]
pub struct ScalableMaskedAddIOp<'a> {
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(res)]
    pub src1: ValueId,
    #[slot(res)]
    pub src2: ValueId,
    #[dtype(i1 = res)]
    pub mask_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept masked_addi_accept_0 {
            input: r#"func.func @arm_sve_abs_diff(%a: vector<[4]xi32>,
                       %b: vector<[4]xi32>)
                       -> vector<[4]xi32> {
  %z = arith.subi %a, %a : vector<[4]xi32>
  %agb = arith.cmpi sge, %a, %b : vector<[4]xi32>
  %bga = arith.cmpi slt, %a, %b : vector<[4]xi32>
  %0 = arm_sve.masked.subi %agb, %a, %b : vector<[4]xi1>,
                                          vector<[4]xi32>
  %1 = arm_sve.masked.subi %bga, %b, %a : vector<[4]xi1>,
                                          vector<[4]xi32>
  %2 = arm_sve.masked.addi %agb, %z, %0 : vector<[4]xi1>,
                                          vector<[4]xi32>
  %3 = arm_sve.masked.addi %bga, %2, %1 : vector<[4]xi1>,
                                          vector<[4]xi32>
  return %3 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_abs_diff(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = arith.subi %arg0, %arg0 : vector<[4]xi32>
    %1 = arith.cmpi sge, %arg0, %arg1 : vector<[4]xi32>
    %2 = arith.cmpi slt, %arg0, %arg1 : vector<[4]xi32>
    %3 = arm_sve.masked.subi %1, %arg0, %arg1 : vector<[4]xi1>, vector<[4]xi32>
    %4 = arm_sve.masked.subi %2, %arg1, %arg0 : vector<[4]xi1>, vector<[4]xi32>
    %5 = arm_sve.masked.addi %1, %0, %3 : vector<[4]xi1>, vector<[4]xi32>
    %6 = arm_sve.masked.addi %2, %5, %4 : vector<[4]xi1>, vector<[4]xi32>
    return %6 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>, sym_name = "arm_sve_abs_diff"}> ({
  ^bb0(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>):
    %0 = "arith.subi"(%arg0, %arg0) <{overflowFlags = #arith.overflow<none>}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %1 = "arith.cmpi"(%arg0, %arg1) <{predicate = 5 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    %2 = "arith.cmpi"(%arg0, %arg1) <{predicate = 2 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    %3 = "arm_sve.masked.subi"(%1, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.masked.subi"(%2, %arg1, %arg0) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.masked.addi"(%1, %0, %3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %6 = "arm_sve.masked.addi"(%2, %5, %4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "func.return"(%6) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept masked_addi_accept_1 {
            input: r#"func.func @arm_sve_masked_arithi(%a: vector<[4]xi32>,
                            %b: vector<[4]xi32>,
                            %c: vector<[4]xi32>,
                            %d: vector<[4]xi32>,
                            %e: vector<[4]xi32>,
                            %mask: vector<[4]xi1>)
                            -> vector<[4]xi32> {
  %0 = arm_sve.masked.muli %mask, %a, %b : vector<[4]xi1>,
                                           vector<[4]xi32>
  %1 = arm_sve.masked.addi %mask, %0, %c : vector<[4]xi1>,
                                           vector<[4]xi32>
  %2 = arm_sve.masked.subi %mask, %1, %d : vector<[4]xi1>,
                                           vector<[4]xi32>
  %3 = arm_sve.masked.divi_signed %mask, %2, %e : vector<[4]xi1>,
                                                  vector<[4]xi32>
  %4 = arm_sve.masked.divi_unsigned %mask, %3, %e : vector<[4]xi1>,
                                                    vector<[4]xi32>
  return %2 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_masked_arithi(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xi32>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xi1>) -> vector<[4]xi32> {
    %0 = arm_sve.masked.muli %arg5, %arg0, %arg1 : vector<[4]xi1>, vector<[4]xi32>
    %1 = arm_sve.masked.addi %arg5, %0, %arg2 : vector<[4]xi1>, vector<[4]xi32>
    %2 = arm_sve.masked.subi %arg5, %1, %arg3 : vector<[4]xi1>, vector<[4]xi32>
    %3 = arm_sve.masked.divi_signed %arg5, %2, %arg4 : vector<[4]xi1>, vector<[4]xi32>
    %4 = arm_sve.masked.divi_unsigned %arg5, %3, %arg4 : vector<[4]xi1>, vector<[4]xi32>
    return %2 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi1>) -> vector<[4]xi32>, sym_name = "arm_sve_masked_arithi"}> ({
  ^bb0(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xi32>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xi1>):
    %0 = "arm_sve.masked.muli"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %1 = "arm_sve.masked.addi"(%arg5, %0, %arg2) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %2 = "arm_sve.masked.subi"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %3 = "arm_sve.masked.divi_signed"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.masked.divi_unsigned"(%arg5, %3, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "func.return"(%2) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept masked_addi_accept_2 {
            input: r#"func.func @arm_sve_arithi_masked(%a: vector<[4]xi32>,
                            %b: vector<[4]xi32>,
                            %c: vector<[4]xi32>,
                            %d: vector<[4]xi32>,
                            %e: vector<[4]xi32>,
                            %mask: vector<[4]xi1>
                            ) -> vector<[4]xi32> {
  %0 = arm_sve.masked.addi %mask, %a, %b : vector<[4]xi1>,
                                           vector<[4]xi32>
  %1 = arm_sve.masked.subi %mask, %0, %c : vector<[4]xi1>,
                                           vector<[4]xi32>
  %2 = arm_sve.masked.muli %mask, %1, %d : vector<[4]xi1>,
                                           vector<[4]xi32>
  %3 = arm_sve.masked.divi_signed %mask, %2, %e : vector<[4]xi1>,
                                                  vector<[4]xi32>
  %4 = arm_sve.masked.divi_unsigned %mask, %3, %e : vector<[4]xi1>,
                                                    vector<[4]xi32>
  return %4 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_arithi_masked(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xi32>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xi1>) -> vector<[4]xi32> {
    %0 = arm_sve.masked.addi %arg5, %arg0, %arg1 : vector<[4]xi1>, vector<[4]xi32>
    %1 = arm_sve.masked.subi %arg5, %0, %arg2 : vector<[4]xi1>, vector<[4]xi32>
    %2 = arm_sve.masked.muli %arg5, %1, %arg3 : vector<[4]xi1>, vector<[4]xi32>
    %3 = arm_sve.masked.divi_signed %arg5, %2, %arg4 : vector<[4]xi1>, vector<[4]xi32>
    %4 = arm_sve.masked.divi_unsigned %arg5, %3, %arg4 : vector<[4]xi1>, vector<[4]xi32>
    return %4 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi1>) -> vector<[4]xi32>, sym_name = "arm_sve_arithi_masked"}> ({
  ^bb0(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xi32>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xi1>):
    %0 = "arm_sve.masked.addi"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %1 = "arm_sve.masked.subi"(%arg5, %0, %arg2) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %2 = "arm_sve.masked.muli"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %3 = "arm_sve.masked.divi_signed"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.masked.divi_unsigned"(%arg5, %3, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "func.return"(%4) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
