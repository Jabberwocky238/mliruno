#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.compressstore`: writes elements selectively from a vector as defined by a mask
///
/// The compress store operation writes elements from a vector into memory as
/// defined by a base with indices and a mask vector. Compression only applies
/// to the innermost dimension. When the mask is set, the corresponding element
/// from the vector is written next to memory.  Otherwise, no action is taken
/// for the element. Informally the semantics are:
///
/// ```text
/// index = i
/// if (mask[0]) base[index++] = value[0]
/// if (mask[1]) base[index++] = value[1]
/// etc.
/// ```
///
/// Note that the index increment is done conditionally.
///
/// If a mask bit is set and the corresponding index is out-of-bounds for the
/// given base, the behavior is undefined. If a mask bit is not set, no value
/// is stored regardless of the index, and the index is allowed to be
/// out-of-bounds.
///
/// The compress store can be used directly where applicable, or can be used
/// during progressively lowering to bring other memory operations closer to
/// hardware ISA support for a compress. The semantics of the operation closely
/// correspond to those of the `llvm.masked.compressstore`
/// [intrinsic](https://llvm.org/docs/LangRef.html#llvm-masked-compressstore-intrinsics).
///
/// An optional `alignment` attribute allows to specify the byte alignment of the
/// store operation. It must be a positive power of 2. The operation must access
/// memory at an address aligned to this boundary. Violating this requirement
/// triggers immediate undefined behavior.
///
/// Note, at the moment this Op is only available for fixed-width vectors.
///
/// Examples:
///
/// ```mlir
/// vector.compressstore %base[%i], %mask, %value
///   : memref<?xf32>, vector<8xi1>, vector<8xf32>
///
/// vector.compressstore %base[%i, %j], %mask, %value
///   : memref<?x?xf32>, vector<16xi1>, vector<16xf32>
/// ```
#[mlir::op(
    "vector.compressstore",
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
pub struct CompressStoreOp<'a> {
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

impl<'a> crate::VerifyOp<'a> for CompressStoreOp<'a> {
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
        accept compressstore_accept_0 {
            input: r#"func.func @compress_store_op(%arg0: memref<?xf32>, %arg1: vector<11xi1>, %arg2: vector<11xf32>) {
  %c0 = arith.constant 0: index
  vector.compressstore %arg0[%c0], %arg1, %arg2 : memref<?xf32>, vector<11xi1>, vector<11xf32>
  return
}
"#,
            custom: r#"module {
  func.func @compress_store_op(%arg0: memref<?xf32>, %arg1: vector<11xi1>, %arg2: vector<11xf32>) {
    %c0 = arith.constant 0 : index
    vector.compressstore %arg0[%c0], %arg1, %arg2 : memref<?xf32>, vector<11xi1>, vector<11xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<11xi1>, vector<11xf32>) -> (), sym_name = "compress_store_op"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<11xi1>, %arg2: vector<11xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "vector.compressstore"(%arg0, %0, %arg1, %arg2) : (memref<?xf32>, index, vector<11xi1>, vector<11xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept compressstore_accept_1 {
            input: r#"func.func @cast_away_compressstore_leading_one_dims(%base: memref<16xf32>, %i: index, %mask: vector<1x4xi1>, %val: vector<1x4xf32>) {
  vector.compressstore %base[%i], %mask, %val : memref<16xf32>, vector<1x4xi1>, vector<1x4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @cast_away_compressstore_leading_one_dims(%arg0: memref<16xf32>, %arg1: index, %arg2: vector<1x4xi1>, %arg3: vector<1x4xf32>) {
    vector.compressstore %arg0[%arg1], %arg2, %arg3 : memref<16xf32>, vector<1x4xi1>, vector<1x4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16xf32>, index, vector<1x4xi1>, vector<1x4xf32>) -> (), sym_name = "cast_away_compressstore_leading_one_dims"}> ({
  ^bb0(%arg0: memref<16xf32>, %arg1: index, %arg2: vector<1x4xi1>, %arg3: vector<1x4xf32>):
    "vector.compressstore"(%arg0, %arg1, %arg2, %arg3) : (memref<16xf32>, index, vector<1x4xi1>, vector<1x4xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept compressstore_accept_2 {
            input: r#"func.func @compress_store_op_index(%arg0: memref<?xindex>, %arg1: vector<11xi1>, %arg2: vector<11xindex>) {
  %c0 = arith.constant 0: index
  vector.compressstore %arg0[%c0], %arg1, %arg2 : memref<?xindex>, vector<11xi1>, vector<11xindex>
  return
}
"#,
            custom: r#"module {
  func.func @compress_store_op_index(%arg0: memref<?xindex>, %arg1: vector<11xi1>, %arg2: vector<11xindex>) {
    %c0 = arith.constant 0 : index
    vector.compressstore %arg0[%c0], %arg1, %arg2 : memref<?xindex>, vector<11xi1>, vector<11xindex>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xindex>, vector<11xi1>, vector<11xindex>) -> (), sym_name = "compress_store_op_index"}> ({
  ^bb0(%arg0: memref<?xindex>, %arg1: vector<11xi1>, %arg2: vector<11xindex>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "vector.compressstore"(%arg0, %0, %arg1, %arg2) : (memref<?xindex>, index, vector<11xi1>, vector<11xindex>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept compressstore_cover_0 {
            input: r#"func.func @compress_store_op_with_alignment(%arg0: memref<?xindex>, %arg1: vector<11xi1>, %arg2: vector<11xindex>, %c0: index) {
  vector.compressstore %arg0[%c0], %arg1, %arg2 { alignment = 8 } : memref<?xindex>, vector<11xi1>, vector<11xindex>
  return
}
"#,
            custom: r#"module {
  func.func @compress_store_op_with_alignment(%arg0: memref<?xindex>, %arg1: vector<11xi1>, %arg2: vector<11xindex>, %arg3: index) {
    vector.compressstore %arg0[%arg3], %arg1, %arg2 {alignment = 8 : i64} : memref<?xindex>, vector<11xi1>, vector<11xindex>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xindex>, vector<11xi1>, vector<11xindex>, index) -> (), sym_name = "compress_store_op_with_alignment"}> ({
  ^bb0(%arg0: memref<?xindex>, %arg1: vector<11xi1>, %arg2: vector<11xindex>, %arg3: index):
    "vector.compressstore"(%arg0, %arg3, %arg1, %arg2) <{alignment = 8 : i64}> : (memref<?xindex>, index, vector<11xi1>, vector<11xindex>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify compressstore_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<11xi1>, vector<11xf32>) -> (), sym_name = "compress_store_op"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<11xi1>, %arg2: vector<11xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "vector.compressstore"(%arg0, %arg1, %arg2) : (memref<?xf32>, vector<11xi1>, vector<11xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'vector.compressstore' op requires 1 indices"#,
        }
    }
}
