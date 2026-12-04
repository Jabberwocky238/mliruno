#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Apply a transposition to a single `linalg.pack` (resp. `linalg.unpack`) and
/// update the `linalg.generic` op that consumes (resp. produces) the operation.
///
/// This transform allows composing a simple `structured.pack` with additional
/// transpositions to e.g. match the data format required by a specific library
/// call or ISA instruction.
///
/// The transpose spec must specify at least one of `outer_perm` or `inner_perm`
/// attributes, which will act upon the `outer_dims_perm` or `inner_dims_pos` of
/// the specified `linalg.pack` or `linalg.unpack` op.
///
/// If the `target` of this op is a `linalg.pack` then a new `tensor.empty` will
/// be created along with transposed versions of the `linalg.pack` and the
/// consuming `linalg.generic`, which is expected to be the sole consumer.
///
/// If the `target` of this op is a `linalg.unpack` then the whole pack / compute
/// / unpack chain will be transposed and transposed clones of `linalg.pack`,
/// the consuming `linalg.generic` and the tail `linalg.pack` will be created.
///
/// #### Return modes
///
/// This operation targets a single `linalg.pack` / `linalg.unpack` op and a
/// single matching `linalg.generic` that consumes / produces the op. Otherwise,
/// it produces a silenceableFailure.
///
/// This operation may produce a silenceableFailure if the transpose spec is
/// ill-formed (i.e. `outer_perm` or `inner_perm` are not permutations of the
/// proper rank) or if the transposition of all involved operations fails for any
/// reason.
///
/// This operation returns 3 handles, one to the transformed LinalgOp, one to
/// the transformed `linalg.pack` and one to the transformed `linalg.unpack`.
/// The last handle for `linalg.unpack` is empty if `target_pack_or_unpack_op`
/// was not itself a `linalg.unpack`.
#[mlir::op("transform.structured.pack_transpose", format = "$target_pack_or_un_pack_op `with_compute_op` `(` $target_linalg_op `)` (`outer_perm` `=` $outer_perm^)? (`inner_perm` `=` $inner_perm^)? attr-dict `:` functional-type($target_pack_or_un_pack_op $target_linalg_op, $packed_op $pack_op $un_pack_op)", results(packed_op, pack_op, un_pack_op))]
pub struct PackTransposeOp<'a> {
    #[slot(target_pack_or_un_pack_op_ty)]
    pub target_pack_or_un_pack_op: ValueId,
    #[slot(target_linalg_op_ty)]
    pub target_linalg_op: ValueId,
    #[attr(dense = "i64", default = "{}", optional)]
    pub outer_perm: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub inner_perm: Option<Attribute<'a>>,
    pub target_pack_or_un_pack_op_ty: Type<'a>,
    pub target_linalg_op_ty: Type<'a>,
    pub packed_op: Type<'a>,
    pub pack_op: Type<'a>,
    pub un_pack_op: Type<'a>,
}
