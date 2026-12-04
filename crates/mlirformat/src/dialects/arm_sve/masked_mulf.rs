#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.masked.mulf`: masked multiplication for scalable vectors of floats
///
/// The `arm_sve.masked.mulf` operation takes one scalable vector mask
/// and two scalable vector operands, and perform floating point multiplication on active lanes. Inactive lanes will keep the value of
/// the first operand.
#[mlir::op(
    "arm_sve.masked.mulf",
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
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "src2" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "res" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::AnyFloat)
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
pub struct ScalableMaskedMulFOp<'a> {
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
        accept masked_mulf_accept_0 {
            input: r#"func.func @arm_sve_masked_arithf(%a: vector<[4]xf32>,
                            %b: vector<[4]xf32>,
                            %c: vector<[4]xf32>,
                            %d: vector<[4]xf32>,
                            %e: vector<[4]xf32>,
                            %mask: vector<[4]xi1>)
                            -> vector<[4]xf32> {
  %0 = arm_sve.masked.mulf %mask, %a, %b : vector<[4]xi1>,
                                           vector<[4]xf32>
  %1 = arm_sve.masked.addf %mask, %0, %c : vector<[4]xi1>,
                                           vector<[4]xf32>
  %2 = arm_sve.masked.subf %mask, %1, %d : vector<[4]xi1>,
                                           vector<[4]xf32>
  %3 = arm_sve.masked.divf %mask, %2, %e : vector<[4]xi1>,
                                           vector<[4]xf32>
  return %3 : vector<[4]xf32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_masked_arithf(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>, %arg3: vector<[4]xf32>, %arg4: vector<[4]xf32>, %arg5: vector<[4]xi1>) -> vector<[4]xf32> {
    %0 = arm_sve.masked.mulf %arg5, %arg0, %arg1 : vector<[4]xi1>, vector<[4]xf32>
    %1 = arm_sve.masked.addf %arg5, %0, %arg2 : vector<[4]xi1>, vector<[4]xf32>
    %2 = arm_sve.masked.subf %arg5, %1, %arg3 : vector<[4]xi1>, vector<[4]xf32>
    %3 = arm_sve.masked.divf %arg5, %2, %arg4 : vector<[4]xi1>, vector<[4]xf32>
    return %3 : vector<[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xi1>) -> vector<[4]xf32>, sym_name = "arm_sve_masked_arithf"}> ({
  ^bb0(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>, %arg3: vector<[4]xf32>, %arg4: vector<[4]xf32>, %arg5: vector<[4]xi1>):
    %0 = "arm_sve.masked.mulf"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %1 = "arm_sve.masked.addf"(%arg5, %0, %arg2) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %2 = "arm_sve.masked.subf"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %3 = "arm_sve.masked.divf"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    "func.return"(%3) : (vector<[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept masked_mulf_accept_1 {
            input: r#"func.func @arm_sve_arithf_masked(%a: vector<[4]xf32>,
                            %b: vector<[4]xf32>,
                            %c: vector<[4]xf32>,
                            %d: vector<[4]xf32>,
                            %e: vector<[4]xf32>,
                            %mask: vector<[4]xi1>
                            ) -> vector<[4]xf32> {
  %0 = arm_sve.masked.addf %mask, %a, %b : vector<[4]xi1>,
                                           vector<[4]xf32>
  %1 = arm_sve.masked.subf %mask, %0, %c : vector<[4]xi1>,
                                           vector<[4]xf32>
  %2 = arm_sve.masked.mulf %mask, %1, %d : vector<[4]xi1>,
                                           vector<[4]xf32>
  %3 = arm_sve.masked.divf %mask, %2, %e : vector<[4]xi1>,
                                           vector<[4]xf32>
  return %3 : vector<[4]xf32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_arithf_masked(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>, %arg3: vector<[4]xf32>, %arg4: vector<[4]xf32>, %arg5: vector<[4]xi1>) -> vector<[4]xf32> {
    %0 = arm_sve.masked.addf %arg5, %arg0, %arg1 : vector<[4]xi1>, vector<[4]xf32>
    %1 = arm_sve.masked.subf %arg5, %0, %arg2 : vector<[4]xi1>, vector<[4]xf32>
    %2 = arm_sve.masked.mulf %arg5, %1, %arg3 : vector<[4]xi1>, vector<[4]xf32>
    %3 = arm_sve.masked.divf %arg5, %2, %arg4 : vector<[4]xi1>, vector<[4]xf32>
    return %3 : vector<[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xi1>) -> vector<[4]xf32>, sym_name = "arm_sve_arithf_masked"}> ({
  ^bb0(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>, %arg3: vector<[4]xf32>, %arg4: vector<[4]xf32>, %arg5: vector<[4]xi1>):
    %0 = "arm_sve.masked.addf"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %1 = "arm_sve.masked.subf"(%arg5, %0, %arg2) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %2 = "arm_sve.masked.mulf"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %3 = "arm_sve.masked.divf"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    "func.return"(%3) : (vector<[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
