#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.gather`: Gathers elements from memory or ranked tensor into a vector as defined by an     index vector and a mask vector.
///
/// The gather operation returns an n-D vector whose elements are either loaded
/// from a k-D memref or tensor, or taken from an n-D pass-through vector, depending
/// on the values of an n-D mask vector.
///
/// If a mask bit is set, the corresponding result element is taken from `base`
/// at an index defined by k indices and n-D `index_vec`. Otherwise, the element
/// is taken from the pass-through vector. As an example, suppose that `base` is
/// 3-D and the result is 2-D:
///
/// ```mlir
/// func.func @gather_3D_to_2D(
///     %base: memref<?x10x?xf32>, %ofs_0: index, %ofs_1: index, %ofs_2: index,
///     %indices: vector<2x3xi32>, %mask: vector<2x3xi1>,
///     %fall_thru: vector<2x3xf32>) -> vector<2x3xf32> {
///         %result = vector.gather %base[%ofs_0, %ofs_1, %ofs_2]
///                                [%indices], %mask, %fall_thru : [...]
///         return %result : vector<2x3xf32>
/// }
/// ```
///
/// The indexing semantics are then,
///
/// ```text
/// result[i,j] := if mask[i,j] then base[i0, i1, i2 + indices[i,j]]
///                else pass_thru[i,j]
/// ```
/// The index into `base` only varies in the innermost ((k-1)-th) dimension.
///
/// If a mask bit is set and the corresponding index is out-of-bounds for the
/// given base, the behavior is undefined. If a mask bit is not set, the value
/// comes from the pass-through vector regardless of the index, and the index is
/// allowed to be out-of-bounds.
///
/// The gather operation can be used directly where applicable, or can be used
/// during progressively lowering to bring other memory operations closer to
/// hardware ISA support for a gather.
///
/// The memref must have non-negative strides. Negative strides are not supported
/// and will trigger a verification error.
///
/// An optional `alignment` attribute allows to specify the byte alignment of the
/// gather operation. It must be a positive power of 2. The operation must access
/// memory at an address aligned to this boundary. Violating this requirement
/// triggers immediate undefined behavior.
///
/// Examples:
///
/// ```mlir
/// // 1-D memref gathered to 2-D vector.
/// %0 = vector.gather %base[%c0][%v], %mask, %pass_thru
///    : memref<?xf32>, vector<2x16xi32>, vector<2x16xi1>, vector<2x16xf32> into vector<2x16xf32>
///
/// // 2-D memref gathered to 1-D vector.
/// %1 = vector.gather %base[%i, %j][%v], %mask, %pass_thru
///    : memref<16x16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
/// ```
#[mlir::op(
    "vector.gather",
    verifier,
    format = "$base `[` $offsets `]` `[` $indices `]` `,` $mask `,` $pass_thru attr-dict `:` type($base) `,` type($indices) `,` type($mask) `,` type($pass_thru) `into` type($result)",
    results(result),
    effects(read(operand = 0)),
    kinds(results = [K::Vector]),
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
pub struct GatherOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(pass_thru_ty)]
    pub pass_thru: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
    pub indices_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub pass_thru_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for GatherOp<'a> {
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
        accept gather_accept_0 {
            input: r#"func.func @gather(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>) -> vector<3xf32> {
  %0 = arith.constant 0: index
  %1 = vector.gather %arg0[%0][%arg1], %arg2, %arg3 : memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32> into vector<3xf32>
  return %1 : vector<3xf32>
}
"#,
            custom: r#"module {
  func.func @gather(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>) -> vector<3xf32> {
    %c0 = arith.constant 0 : index
    %0 = vector.gather %arg0[%c0] [%arg1], %arg2, %arg3 : memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32> into vector<3xf32>
    return %0 : vector<3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> vector<3xf32>, sym_name = "gather"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "vector.gather"(%arg0, %0, %arg1, %arg2, %arg3) : (memref<?xf32>, index, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> vector<3xf32>
    "func.return"(%1) : (vector<3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gather_accept_1 {
            input: r#"func.func @gather(%base: memref<?xf32>, %index: vector<3xi32>, %mask: vector<3xi1>, %passthru: vector<3xf32>) -> vector<3xf32> {
  %0 = arith.constant 0: index
  %1 = vector.gather %base[%0][%index], %mask, %passthru : memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32> into vector<3xf32>
  return %1 : vector<3xf32>
}
"#,
            custom: r#"module {
  func.func @gather(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>) -> vector<3xf32> {
    %c0 = arith.constant 0 : index
    %0 = vector.gather %arg0[%c0] [%arg1], %arg2, %arg3 : memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32> into vector<3xf32>
    return %0 : vector<3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> vector<3xf32>, sym_name = "gather"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "vector.gather"(%arg0, %0, %arg1, %arg2, %arg3) : (memref<?xf32>, index, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> vector<3xf32>
    "func.return"(%1) : (vector<3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gather_accept_2 {
            input: r#"func.func @gather_with_alignment(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>, %0: index) -> vector<3xf32> {
  %1 = vector.gather %arg0[%0][%arg1], %arg2, %arg3 {alignment = 8} : memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32> into vector<3xf32>
  return %1 : vector<3xf32>
}
"#,
            custom: r#"module {
  func.func @gather_with_alignment(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>, %arg4: index) -> vector<3xf32> {
    %0 = vector.gather %arg0[%arg4] [%arg1], %arg2, %arg3 {alignment = 8 : i64} : memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32> into vector<3xf32>
    return %0 : vector<3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>, index) -> vector<3xf32>, sym_name = "gather_with_alignment"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>, %arg4: index):
    %0 = "vector.gather"(%arg0, %arg4, %arg1, %arg2, %arg3) <{alignment = 8 : i64}> : (memref<?xf32>, index, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> vector<3xf32>
    "func.return"(%0) : (vector<3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gather_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> vector<3xf32>, sym_name = "gather"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: vector<3xi32>, %arg2: vector<3xi1>, %arg3: vector<3xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "vector.gather"(%arg0, %arg1, %arg2, %arg3) : (memref<?xf32>, vector<3xi32>, vector<3xi1>, vector<3xf32>) -> vector<3xf32>
    "func.return"(%1) : (vector<3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'vector.gather' op requires 1 indices"#,
        }
    }
}
