#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.expandload`: reads elements from memory and spreads them into a vector as defined by a mask
///
/// The expand load reads elements from memory into a vector as defined by a
/// base with indices and a mask vector. Expansion only applies to the innermost
/// dimension. When the mask is set, the next element is read from memory.
/// Otherwise, the corresponding element is taken from a pass-through vector.
/// Informally the semantics are:
///
/// ```text
/// index = i
/// result[0] := if mask[0] then base[index++] else pass_thru[0]
/// result[1] := if mask[1] then base[index++] else pass_thru[1]
/// etc.
/// ```
///
/// Note that the index increment is done conditionally.
///
/// If a mask bit is set and the corresponding index is out-of-bounds for the
/// given base, the behavior is undefined. If a mask bit is not set, the value
/// comes from the pass-through vector regardless of the index, and the index is
/// allowed to be out-of-bounds.
///
/// The expand load can be used directly where applicable, or can be used
/// during progressively lowering to bring other memory operations closer to
/// hardware ISA support for an expand. The semantics of the operation closely
/// correspond to those of the `llvm.masked.expandload`
/// [intrinsic](https://llvm.org/docs/LangRef.html#llvm-masked-expandload-intrinsics).
///
/// An optional `alignment` attribute allows to specify the byte alignment of the
/// load operation. It must be a positive power of 2. The operation must access
/// memory at an address aligned to this boundary. Violating this requirement
/// triggers immediate undefined behavior.
///
/// Note, at the moment this Op is only available for fixed-width vectors.
///
/// Examples:
///
/// ```mlir
/// %0 = vector.expandload %base[%i], %mask, %pass_thru
///    : memref<?xf32>, vector<8xi1>, vector<8xf32> into vector<8xf32>
///
/// %1 = vector.expandload %base[%i, %j], %mask, %pass_thru
///    : memref<?x?xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
/// ```
#[mlir::op(
    "vector.expandload",
    verifier,
    format = "$base `[` $indices `]` `,` $mask `,` $pass_thru attr-dict `:` type($base) `,` type($mask) `,` type($pass_thru) `into` type($result)",
    results(result),
    effects(read(operand = 0)),
    kinds(results = [K::Vector]),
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
        "pass_thru" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ExpandLoadOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(pass_thru_ty)]
    pub pass_thru: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub pass_thru_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for ExpandLoadOp<'a> {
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
        accept expandload_accept_0 {
            input: r#"func.func @expand_load_op(%arg0: memref<?xf32>, %arg1: vector<11xi1>, %arg2: vector<11xf32>) -> vector<11xf32> {
  %c0 = arith.constant 0: index
  %0 = vector.expandload %arg0[%c0], %arg1, %arg2 : memref<?xf32>, vector<11xi1>, vector<11xf32> into vector<11xf32>
  return %0 : vector<11xf32>
}
"#,
            custom: r#"module {
  func.func @expand_load_op(%arg0: memref<?xf32>, %arg1: vector<11xi1>, %arg2: vector<11xf32>) -> vector<11xf32> {
    %c0 = arith.constant 0 : index
    %0 = vector.expandload %arg0[%c0], %arg1, %arg2 : memref<?xf32>, vector<11xi1>, vector<11xf32> into vector<11xf32>
    return %0 : vector<11xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<11xi1>, vector<11xf32>) -> vector<11xf32>, sym_name = "expand_load_op"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<11xi1>, %arg2: vector<11xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "vector.expandload"(%arg0, %0, %arg1, %arg2) : (memref<?xf32>, index, vector<11xi1>, vector<11xf32>) -> vector<11xf32>
    "func.return"(%1) : (vector<11xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept expandload_accept_1 {
            input: r#"func.func @cast_away_expandload_leading_one_dims(%base: memref<16xf32>, %i: index, %mask: vector<1x4xi1>, %pass: vector<1x4xf32>) -> vector<1x4xf32> {
  %0 = vector.expandload %base[%i], %mask, %pass : memref<16xf32>, vector<1x4xi1>, vector<1x4xf32> into vector<1x4xf32>
  return %0 : vector<1x4xf32>
}
"#,
            custom: r#"module {
  func.func @cast_away_expandload_leading_one_dims(%arg0: memref<16xf32>, %arg1: index, %arg2: vector<1x4xi1>, %arg3: vector<1x4xf32>) -> vector<1x4xf32> {
    %0 = vector.expandload %arg0[%arg1], %arg2, %arg3 : memref<16xf32>, vector<1x4xi1>, vector<1x4xf32> into vector<1x4xf32>
    return %0 : vector<1x4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16xf32>, index, vector<1x4xi1>, vector<1x4xf32>) -> vector<1x4xf32>, sym_name = "cast_away_expandload_leading_one_dims"}> ({
  ^bb0(%arg0: memref<16xf32>, %arg1: index, %arg2: vector<1x4xi1>, %arg3: vector<1x4xf32>):
    %0 = "vector.expandload"(%arg0, %arg1, %arg2, %arg3) : (memref<16xf32>, index, vector<1x4xi1>, vector<1x4xf32>) -> vector<1x4xf32>
    "func.return"(%0) : (vector<1x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept expandload_accept_2 {
            input: r#"func.func @expand_load_op_index(%arg0: memref<?xindex>, %arg1: vector<11xi1>, %arg2: vector<11xindex>) -> vector<11xindex> {
  %c0 = arith.constant 0: index
  %0 = vector.expandload %arg0[%c0], %arg1, %arg2 : memref<?xindex>, vector<11xi1>, vector<11xindex> into vector<11xindex>
  return %0 : vector<11xindex>
}
"#,
            custom: r#"module {
  func.func @expand_load_op_index(%arg0: memref<?xindex>, %arg1: vector<11xi1>, %arg2: vector<11xindex>) -> vector<11xindex> {
    %c0 = arith.constant 0 : index
    %0 = vector.expandload %arg0[%c0], %arg1, %arg2 : memref<?xindex>, vector<11xi1>, vector<11xindex> into vector<11xindex>
    return %0 : vector<11xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xindex>, vector<11xi1>, vector<11xindex>) -> vector<11xindex>, sym_name = "expand_load_op_index"}> ({
  ^bb0(%arg0: memref<?xindex>, %arg1: vector<11xi1>, %arg2: vector<11xindex>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "vector.expandload"(%arg0, %0, %arg1, %arg2) : (memref<?xindex>, index, vector<11xi1>, vector<11xindex>) -> vector<11xindex>
    "func.return"(%1) : (vector<11xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept expandload_cover_0 {
            input: r#"func.func @expand_load_op_with_alignment(%arg0: memref<?xindex>, %arg1: vector<11xi1>, %arg2: vector<11xindex>, %c0: index) -> vector<11xindex> {
  %0 = vector.expandload %arg0[%c0], %arg1, %arg2 { alignment = 8 } : memref<?xindex>, vector<11xi1>, vector<11xindex> into vector<11xindex>
  return %0 : vector<11xindex>
}
"#,
            custom: r#"module {
  func.func @expand_load_op_with_alignment(%arg0: memref<?xindex>, %arg1: vector<11xi1>, %arg2: vector<11xindex>, %arg3: index) -> vector<11xindex> {
    %0 = vector.expandload %arg0[%arg3], %arg1, %arg2 {alignment = 8 : i64} : memref<?xindex>, vector<11xi1>, vector<11xindex> into vector<11xindex>
    return %0 : vector<11xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xindex>, vector<11xi1>, vector<11xindex>, index) -> vector<11xindex>, sym_name = "expand_load_op_with_alignment"}> ({
  ^bb0(%arg0: memref<?xindex>, %arg1: vector<11xi1>, %arg2: vector<11xindex>, %arg3: index):
    %0 = "vector.expandload"(%arg0, %arg3, %arg1, %arg2) <{alignment = 8 : i64}> : (memref<?xindex>, index, vector<11xi1>, vector<11xindex>) -> vector<11xindex>
    "func.return"(%0) : (vector<11xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify expandload_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<11xi1>, vector<11xf32>) -> vector<11xf32>, sym_name = "expand_load_op"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<11xi1>, %arg2: vector<11xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "vector.expandload"(%arg0, %arg1, %arg2) : (memref<?xf32>, vector<11xi1>, vector<11xf32>) -> vector<11xf32>
    "func.return"(%1) : (vector<11xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'vector.expandload' op requires 1 indices"#,
        }
    }
}
