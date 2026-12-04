#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.atomic_rmw`: Atomic read-modify-write operation on the TensorDesc.
///
/// The `xegpu.atomic_rmw` operation provides a way to perform a read-modify-write
/// operation on the region described by the `TensorDesc` free from data races. The
/// `kind` enumeration specifies the modification to be performed, The `mask` operand
/// has the same shape with `TensorDesc`, and is used to enable or disable specific
/// data points of the `TensorDesc`. The `value` operand represents the new value to
/// be applied during the modification.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
/// - `kind`: An attribute that specifies the atomic operation to be performed
///   (e.g., add, min, max, exchange, etc.).
///
/// - `tensorDesc`: A `TensorDesc` describing the memory region on which the atomic
///   read-modify-write is performed.
///
/// - `mask`: A predicate mask with the same shape as `tensorDesc`. Only elements
///   with a true (non-zero) mask value participate in the atomic operation;
///   masked-out elements are not modified.
///
/// - `value`: The input values used by the atomic operation. It must have the same
///   shape and element type as `tensorDesc` and `result`.
///
/// - `layout`: [optional] An attribute that identifies the operation as an anchor,
///   enabling users to assign a layout that governs distribution at the subgroup
///   and/or lane level. Only valid at workgroup and subgroup levels.
#[mlir::op(
    "xegpu.atomic_rmw",
    format = "$kind $tensorDesc `,` $mask `,` $value attr-dict `:` qualified(type($tensorDesc)) `,` type($mask) `,` type($value) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(
        read(op),
        write(op)
    ),
    ods("kind" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            12,
            13,
            14,
            15
        ])
    }),
    kinds(
        operands = [
            K::Any,
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "tensorDesc" = Tp::Dialect("xegpu.tensor_desc"),
        "mask" = Tp::And(&[
            Tp::FixedVector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ]),
        "value" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(1),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(4),
                    Some(Sign::Signless)
                ),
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
                ),
                Tp::Int(
                    Some(1),
                    Some(Sign::Signed)
                ),
                Tp::Int(
                    Some(8),
                    Some(Sign::Signed)
                ),
                Tp::Int(
                    Some(16),
                    Some(Sign::Signed)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signed)
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Signed)
                ),
                Tp::Int(
                    Some(1),
                    Some(Sign::Unsigned)
                ),
                Tp::Int(
                    Some(8),
                    Some(Sign::Unsigned)
                ),
                Tp::Int(
                    Some(16),
                    Some(Sign::Unsigned)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Unsigned)
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Unsigned)
                ),
                Tp::Float(FloatKind::F4E2M1FN),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2),
                Tp::Float(FloatKind::F8E8M0FNU),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::TF32)
            ])),
            Tp::Or(&[
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    2
                ),
                Tp::Rank(
                    Cmp::Eq,
                    3
                ),
                Tp::Rank(
                    Cmp::Eq,
                    4
                ),
                Tp::Rank(
                    Cmp::Eq,
                    5
                ),
                Tp::Rank(
                    Cmp::Eq,
                    6
                ),
                Tp::Rank(
                    Cmp::Eq,
                    7
                ),
                Tp::Rank(
                    Cmp::Eq,
                    8
                )
            ])
        ]),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(1),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(4),
                    Some(Sign::Signless)
                ),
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
                ),
                Tp::Int(
                    Some(1),
                    Some(Sign::Signed)
                ),
                Tp::Int(
                    Some(8),
                    Some(Sign::Signed)
                ),
                Tp::Int(
                    Some(16),
                    Some(Sign::Signed)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signed)
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Signed)
                ),
                Tp::Int(
                    Some(1),
                    Some(Sign::Unsigned)
                ),
                Tp::Int(
                    Some(8),
                    Some(Sign::Unsigned)
                ),
                Tp::Int(
                    Some(16),
                    Some(Sign::Unsigned)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Unsigned)
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Unsigned)
                ),
                Tp::Float(FloatKind::F4E2M1FN),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2),
                Tp::Float(FloatKind::F8E8M0FNU),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::TF32)
            ])),
            Tp::Or(&[
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    2
                ),
                Tp::Rank(
                    Cmp::Eq,
                    3
                ),
                Tp::Rank(
                    Cmp::Eq,
                    4
                ),
                Tp::Rank(
                    Cmp::Eq,
                    5
                ),
                Tp::Rank(
                    Cmp::Eq,
                    6
                ),
                Tp::Rank(
                    Cmp::Eq,
                    7
                ),
                Tp::Rank(
                    Cmp::Eq,
                    8
                )
            ])
        ])
    ),
    matches(
        "all of {tensorDesc, value, result} have same element type" = Same(
            What::Elem,
            &[
                "tensorDesc",
                "value",
                "result"
            ]
        ),
        "all of {tensorDesc, value, result} have same shape" = Same(
            What::Shape,
            &[
                "tensorDesc",
                "value",
                "result"
            ]
        )
    )
)]
pub struct AtomicRMWOp<'a> {
    #[slot(tensor_desc_ty, name = "tensorDesc")]
    pub tensor_desc: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(int = "i64")]
    pub kind: AtomicRMWKind,
    pub layout: Option<Attribute<'a>>,
    #[dtype(strip = "xegpu.tensor_desc")]
    pub tensor_desc_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub value_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomic_rmw_hand {
            input: r#"gpu.module @m {
  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {
    %r = xegpu.atomic_rmw addf %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw addf %arg0, %arg2, %arg1 : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 0 : i64}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_rmw_cover_0 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 0 : i64, layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw addf %arg0, %arg2, %arg1 {layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>} : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 0 : i64, layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
