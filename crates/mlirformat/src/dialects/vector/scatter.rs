#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.scatter`: scatters elements from a vector into memory or ranked tensor as defined by an index vector     and a mask vector
///
/// The scatter operation stores elements from a n-D vector into memory or ranked tensor as
/// defined by a base with indices and an additional n-D index vector, but
/// only if the corresponding bit in a n-D mask vector is set. Otherwise, no
/// action is taken for that element. Informally the semantics are:
/// ```text
/// if (mask[0]) base[index[0]] = value[0]
/// if (mask[1]) base[index[1]] = value[1]
/// etc.
/// ```
///
/// If a mask bit is set and the corresponding index is out-of-bounds for the
/// given base, the behavior is undefined. If a mask bit is not set, no value
/// is stored regardless of the index, and the index is allowed to be
/// out-of-bounds.
///
/// If the index vector contains two or more duplicate indices, the behavior is
/// undefined. Underlying implementation may enforce strict sequential
/// semantics.
/// TODO: always enforce strict sequential semantics?
///
/// The scatter operation can be used directly where applicable, or can be used
/// during progressively lowering to bring other memory operations closer to
/// hardware ISA support for a scatter. The semantics of the operation closely
/// correspond to those of the `llvm.masked.scatter`
/// [intrinsic](https://llvm.org/docs/LangRef.html#llvm-masked-scatter-intrinsics).
///
/// The memref must have non-negative strides. Negative strides are not supported
/// and will trigger a verification error.
///
/// An optional `alignment` attribute allows to specify the byte alignment of the
/// scatter operation. It must be a positive power of 2. The operation must access
/// memory at an address aligned to this boundary. Violating this requirement
/// triggers immediate undefined behavior.
///
/// Examples:
///
/// ```mlir
/// vector.scatter %base[%c0][%v], %mask, %value
///     : memref<?xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32>
///
/// vector.scatter %base[%i, %j][%v], %mask, %value
///     : memref<16x16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32>
/// ```
#[mlir::op(
    "vector.scatter",
    verifier,
    format = "$base `[` $offsets `]` `[` $indices `]` `,` $mask `,` $valueToStore attr-dict `:` type($base) `,` type($indices) `,` type($mask) `,` type($valueToStore) (`->` type($result)^)?",
    results(result),
    effects(write(operand = 0)),
    types(
        "base" = Tp::And(&[
            Tp::Or(&[
                Tp::Tensor,
                Tp::MemRef
            ]),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "offsets" = Tp::Index,
        "indices" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    None
                ),
                Tp::Index
            ]))
        ]),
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
        ]),
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ScatterOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
    pub indices_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub value_to_store_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for ScatterOp<'a> {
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
        accept scatter_accept_0 {
            input: r#"func.func @scatter(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>) {
  %0 = arith.constant 0: index
  vector.scatter %arg0[%0][%arg1], %arg2, %arg3 : memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>
  return
}
"#,
            custom: r#"module {
  func.func @scatter(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>) {
    %c0 = arith.constant 0 : index
    vector.scatter %arg0[%c0] [%arg1], %arg2, %arg3 : memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> (), sym_name = "scatter"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "vector.scatter"(%arg0, %0, %arg1, %arg2, %arg3) : (memref<?xf32>, index, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scatter_accept_1 {
            input: r#"func.func @scatter(%base: memref<?xf32>, %index: vector<3xi32>, %mask: vector<3xi1>, %value: vector<3xf32>) {
  %0 = arith.constant 0: index
  vector.scatter %base[%0][%index], %mask, %value : memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>
  return
}
"#,
            custom: r#"module {
  func.func @scatter(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>) {
    %c0 = arith.constant 0 : index
    vector.scatter %arg0[%c0] [%arg1], %arg2, %arg3 : memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> (), sym_name = "scatter"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "vector.scatter"(%arg0, %0, %arg1, %arg2, %arg3) : (memref<?xf32>, index, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scatter_accept_2 {
            input: r#"func.func @scatter_with_alignment(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>, %0: index) {
  vector.scatter %arg0[%0][%arg1], %arg2, %arg3 { alignment = 8 } : memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>
  return
}
"#,
            custom: r#"module {
  func.func @scatter_with_alignment(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>, %arg4: index) {
    vector.scatter %arg0[%arg4] [%arg1], %arg2, %arg3 {alignment = 8 : i64} : memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>, index) -> (), sym_name = "scatter_with_alignment"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>, %arg4: index):
    "vector.scatter"(%arg0, %arg4, %arg1, %arg2, %arg3) <{alignment = 8 : i64}> : (memref<?xf32>, index, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scatter_cover_0 {
            input: r#"func.func @scatter(%base: tensor<16x16xf32>, %v: vector<16xi32>, 
                  %mask: vector<16xi1>, %value: vector<16xf32>) -> tensor<16x16xf32> {
  %c0 = arith.constant 0 : index
  %0 = vector.scatter %base[%c0, %c0][%v], %mask, %value
      : tensor<16x16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32> -> tensor<16x16xf32>
  return %0 : tensor<16x16xf32>
}
"#,
            custom: r#"module {
  func.func @scatter(%arg0: tensor<16x16xf32>, %arg1: vector<16xi32>, %arg2: vector<16xi1>, %arg3: vector<16xf32>) -> tensor<16x16xf32> {
    %c0 = arith.constant 0 : index
    %0 = vector.scatter %arg0[%c0, %c0] [%arg1], %arg2, %arg3 : tensor<16x16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32> -> tensor<16x16xf32>
    return %0 : tensor<16x16xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<16x16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32>) -> tensor<16x16xf32>, sym_name = "scatter"}> ({
  ^bb0(%arg0: tensor<16x16xf32>, %arg1: vector<16xi32>, %arg2: vector<16xi1>, %arg3: vector<16xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "vector.scatter"(%arg0, %0, %0, %arg1, %arg2, %arg3) : (tensor<16x16xf32>, index, index, vector<16xi32>, vector<16xi1>, vector<16xf32>) -> tensor<16x16xf32>
    "func.return"(%1) : (tensor<16x16xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify scatter_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> (), sym_name = "scatter"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "vector.scatter"(%arg0, %arg1, %arg2, %arg3) : (memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'vector.scatter' op requires 1 indices"#,
        }
    }
}
