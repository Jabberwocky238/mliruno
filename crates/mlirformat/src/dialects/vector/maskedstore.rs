#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.maskedstore`: stores elements from a vector into memory as defined by a mask vector
///
/// The masked store operation writes elements from a vector into memory
/// as defined by a base with indices and a mask vector. When the mask is
/// set, the corresponding element from the vector is written to memory. Otherwise,
/// no action is taken for the element. Informally the semantics are:
/// ```text
/// if (mask[0]) base[i+0] = value[0]
/// if (mask[1]) base[i+1] = value[1]
/// etc.
/// ```
///
/// If a mask bit is set and the corresponding index is out-of-bounds for the
/// given base, the behavior is undefined. If a mask bit is not set, no value
/// is stored regardless of the index, and the index is allowed to be
/// out-of-bounds.
///
/// The masked store can be used directly where applicable, or can be used
/// during progressively lowering to bring other memory operations closer to
/// hardware ISA support for a masked store. The semantics of the operation
/// closely correspond to those of the `llvm.masked.store`
/// [intrinsic](https://llvm.org/docs/LangRef.html#llvm-masked-store-intrinsics).
///
/// Examples:
///
/// ```mlir
/// vector.maskedstore %base[%i], %mask, %value
///   : memref<?xf32>, vector<8xi1>, vector<8xf32>
///
/// vector.maskedstore %base[%i, %j], %mask, %value
///   : memref<?x?xf32>, vector<16xi1>, vector<16xf32>
/// ```
///
/// The memref must have non-negative strides. Negative strides are not supported
/// and will trigger a verification error.
///
/// An optional `alignment` attribute allows to specify the byte alignment of the
/// store operation. It must be a positive power of 2. The operation must access
/// memory at an address aligned to this boundary. Violating this requirement
/// triggers immediate undefined behavior.
#[mlir::op(
    "vector.maskedstore",
    verifier,
    format = "$base `[` $indices `]` `,` $mask `,` $valueToStore attr-dict `:` type($base) `,` type($mask) `,` type($valueToStore)",
    effects(write(operand = 0)),
    types(
        "base" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index,
        "mask" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ]),
        "valueToStore" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct MaskedStoreOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub value_to_store_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for MaskedStoreOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some((rank, _)) = crate::op::index_count_mismatch(ssa, op, 0, 1) {
                return Err(alloc::format!("requires {rank} indices"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept maskedstore_accept_0 {
            input: r#"func.func @masked_store(%arg0: memref<?xf32>, %arg1: vector<16xi1>, %arg2: vector<16xf32>) {
  %c0 = arith.constant 0: index
  vector.maskedstore %arg0[%c0], %arg1, %arg2 : memref<?xf32>, vector<16xi1>, vector<16xf32>
  return
}
"#,
            custom: r#"module {
  func.func @masked_store(%arg0: memref<?xf32>, %arg1: vector<16xi1>, %arg2: vector<16xf32>) {
    %c0 = arith.constant 0 : index
    vector.maskedstore %arg0[%c0], %arg1, %arg2 : memref<?xf32>, vector<16xi1>, vector<16xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<16xi1>, vector<16xf32>) -> (), sym_name = "masked_store"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<16xi1>, %arg2: vector<16xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "vector.maskedstore"(%arg0, %0, %arg1, %arg2) : (memref<?xf32>, index, vector<16xi1>, vector<16xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept maskedstore_accept_1 {
            input: r#"func.func @masked_store(%base: memref<?xf32>, %mask: vector<16xi1>, %passthru: vector<16xf32>) {
  %c0 = arith.constant 0: index
  vector.maskedstore %base[%c0], %mask, %passthru : memref<?xf32>, vector<16xi1>, vector<16xf32>
  return
}
"#,
            custom: r#"module {
  func.func @masked_store(%arg0: memref<?xf32>, %arg1: vector<16xi1>, %arg2: vector<16xf32>) {
    %c0 = arith.constant 0 : index
    vector.maskedstore %arg0[%c0], %arg1, %arg2 : memref<?xf32>, vector<16xi1>, vector<16xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<16xi1>, vector<16xf32>) -> (), sym_name = "masked_store"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<16xi1>, %arg2: vector<16xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "vector.maskedstore"(%arg0, %0, %arg1, %arg2) : (memref<?xf32>, index, vector<16xi1>, vector<16xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept maskedstore_accept_2 {
            input: r#"func.func @cast_away_maskedstore_leading_one_dims(%base: memref<16xf32>, %i: index, %mask: vector<1x4xi1>, %val: vector<1x4xf32>) {
  vector.maskedstore %base[%i], %mask, %val : memref<16xf32>, vector<1x4xi1>, vector<1x4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @cast_away_maskedstore_leading_one_dims(%arg0: memref<16xf32>, %arg1: index, %arg2: vector<1x4xi1>, %arg3: vector<1x4xf32>) {
    vector.maskedstore %arg0[%arg1], %arg2, %arg3 : memref<16xf32>, vector<1x4xi1>, vector<1x4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16xf32>, index, vector<1x4xi1>, vector<1x4xf32>) -> (), sym_name = "cast_away_maskedstore_leading_one_dims"}> ({
  ^bb0(%arg0: memref<16xf32>, %arg1: index, %arg2: vector<1x4xi1>, %arg3: vector<1x4xf32>):
    "vector.maskedstore"(%arg0, %arg1, %arg2, %arg3) : (memref<16xf32>, index, vector<1x4xi1>, vector<1x4xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept maskedstore_cover_0 {
            input: r#"func.func @vector_maskedstore_rank0(%arg0: memref<f32>, %arg3: vector<1xi1>, %arg4: vector<1xf32>) {
  vector.maskedstore %arg0[], %arg3, %arg4 : memref<f32>, vector<1xi1>, vector<1xf32>
  return
}
"#,
            custom: r#"module {
  func.func @vector_maskedstore_rank0(%arg0: memref<f32>, %arg1: vector<1xi1>, %arg2: vector<1xf32>) {
    vector.maskedstore %arg0[], %arg1, %arg2 : memref<f32>, vector<1xi1>, vector<1xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, vector<1xi1>, vector<1xf32>) -> (), sym_name = "vector_maskedstore_rank0"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: vector<1xi1>, %arg2: vector<1xf32>):
    "vector.maskedstore"(%arg0, %arg1, %arg2) : (memref<f32>, vector<1xi1>, vector<1xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept maskedstore_cover_1 {
            input: r#"func.func @masked_store_with_alignment(%arg0: memref<?xf32>, %arg1: vector<16xi1>, %arg2: vector<16xf32>, %arg3: index) {
  vector.maskedstore %arg0[%arg3], %arg1, %arg2 { alignment = 2 } : memref<?xf32>, vector<16xi1>, vector<16xf32>
  return
}
"#,
            custom: r#"module {
  func.func @masked_store_with_alignment(%arg0: memref<?xf32>, %arg1: vector<16xi1>, %arg2: vector<16xf32>, %arg3: index) {
    vector.maskedstore %arg0[%arg3], %arg1, %arg2 {alignment = 2 : i64} : memref<?xf32>, vector<16xi1>, vector<16xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<16xi1>, vector<16xf32>, index) -> (), sym_name = "masked_store_with_alignment"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<16xi1>, %arg2: vector<16xf32>, %arg3: index):
    "vector.maskedstore"(%arg0, %arg3, %arg1, %arg2) <{alignment = 2 : i64}> : (memref<?xf32>, index, vector<16xi1>, vector<16xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
