#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_neon.intr.usmmla`: Unsignged and signed matrix-matrix multiply and accumulate op
///
/// USMMLA: Signed integer matrix multiply-accumulate.
///
/// Unsigned and signed 8-bit integer matrix multiply-accumulate. This
/// instruction multiplies the 2x8 matrix of unsigned 8-bit integer values in
/// the first source vector by the 8x2 matrix of signed 8-bit integer values in
/// the second source vector. The resulting 2x2 32-bit integer matrix product is
/// destructively added to the 32-bit integer matrix accumulator in the
/// destination vector. This is equivalent to performing an 8-way dot product
///  per destination element.
///
///
/// Source:
/// https://developer.arm.com/architectures/instruction-sets/intrinsics/#f:@navigationhierarchiessimdisa=[Neon]&q=usmmla
#[mlir::op(
    "arm_neon.intr.usmmla",
    format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "acc" = Tp::And(&[
            Tp::Shape(&[4]),
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ))
        ]),
        "src1" = Tp::And(&[
            Tp::Shape(&[16]),
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(8),
                Some(Sign::Signless)
            ))
        ]),
        "src2" = Tp::And(&[
            Tp::Shape(&[16]),
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(8),
                Some(Sign::Signless)
            ))
        ]),
        "res" = Tp::And(&[
            Tp::Shape(&[4]),
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ))
        ])
    ),
    matches(
        "all of {src1, src2} have same type" = Same(
            What::Type,
            &[
                "src1",
                "src2"
            ]
        ),
        "all of {acc, res} have same type" = Same(
            What::Type,
            &[
                "acc",
                "res"
            ]
        )
    )
)]
pub struct UsmmlaOp<'a> {
    #[slot(res)]
    pub acc: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src1_ty)]
    pub src2: ValueId,
    pub src1_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_usmmla_accept_0 {
            input: r#"func.func @arm_neon_usmmla(%a: vector<16xi8>,
                            %b: vector<16xi8>,
                            %c: vector<4xi32>) -> vector<4xi32> {
  %0 = arm_neon.intr.usmmla %c, %a, %b : vector<16xi8> to vector<4xi32>
  return %0 : vector<4xi32>
}
"#,
            custom: r#"module {
  func.func @arm_neon_usmmla(%arg0: vector<16xi8>, %arg1: vector<16xi8>, %arg2: vector<4xi32>) -> vector<4xi32> {
    %0 = arm_neon.intr.usmmla %arg2, %arg0, %arg1 : vector<16xi8> to vector<4xi32>
    return %0 : vector<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16xi8>, vector<16xi8>, vector<4xi32>) -> vector<4xi32>, sym_name = "arm_neon_usmmla"}> ({
  ^bb0(%arg0: vector<16xi8>, %arg1: vector<16xi8>, %arg2: vector<4xi32>):
    %0 = "arm_neon.intr.usmmla"(%arg2, %arg0, %arg1) : (vector<4xi32>, vector<16xi8>, vector<16xi8>) -> vector<4xi32>
    "func.return"(%0) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intr_usmmla_accept_1 {
            input: r#"llvm.func @arm_neon_usmmla(%arg0: vector<16xi8>,
                          %arg1: vector<16xi8>,
                          %arg2: vector<4xi32>) -> vector<4xi32> {
  %0 = "arm_neon.intr.usmmla"(%arg2, %arg0, %arg1) :
    (vector<4xi32>, vector<16xi8>, vector<16xi8>)
        -> vector<4xi32>
  llvm.return %0 : vector<4xi32>
}
"#,
            custom: r#"module {
  llvm.func @arm_neon_usmmla(%arg0: vector<16xi8>, %arg1: vector<16xi8>, %arg2: vector<4xi32>) -> vector<4xi32> {
    %0 = arm_neon.intr.usmmla %arg2, %arg0, %arg1 : vector<16xi8> to vector<4xi32>
    llvm.return %0 : vector<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xi32> (vector<16xi8>, vector<16xi8>, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_neon_usmmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<16xi8>, %arg1: vector<16xi8>, %arg2: vector<4xi32>):
    %0 = "arm_neon.intr.usmmla"(%arg2, %arg0, %arg1) : (vector<4xi32>, vector<16xi8>, vector<16xi8>) -> vector<4xi32>
    "llvm.return"(%0) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify intr_usmmla_reject_verify_2 {
            input: r#"func.func @usmmla_invalid_dimensions(%a: vector<8xi32>,
                                     %b: vector<32xi8>,
                                     %c: vector<32xi8>) -> vector<8xi32> {
  %0 = arm_neon.intr.usmmla %a, %b, %c : vector<32xi8> to vector<8xi32>
  return %0 : vector<8xi32>
}
"#,
            error: r#"'arm_neon.intr.usmmla' op operand #0 must be a vector with length 4 of 32-bit signless integer values, but got 'vector<8xi32>'"#,
        }
        reject_verify intr_usmmla_reject_verify_3 {
            input: r#"func.func @usmmla_invalid_input_types(%a: vector<4xi32>,
                                      %b: vector<16xi4>,
                                      %c: vector<16xi4>) -> vector<4xi32> {
  %0 = arm_neon.intr.usmmla %a, %b, %c : vector<16xi4> to vector<4xi32>
  return %0 : vector<4xi32>
}
"#,
            error: r#"'arm_neon.intr.usmmla' op operand #1 must be a vector with length 16 of 8-bit signless integer values, but got 'vector<16xi4>'"#,
        }
    }
}
