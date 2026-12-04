#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.scatter`: scatter a tensor into a destination tensor at specified indices
///
/// The `scatter` operation inserts a `source` tensor into a `dest` tensor at
/// the given indices.
///
/// In its most general form, the tensor of indices specifies all the coordinates
/// of every element to insert (i.e. COO format, without the payload).
/// The indices are expected to be confined to coordinate values that fit the
/// range of the `dest` tensor, otherwise the behavior is undefined.
///
/// The leading dimensions of the index tensor must match that of the dest
/// tensor. The trailing dimensions of the dest tensor must match those of the
/// source tensor by omitting the dimensions specified in scatter_dims
/// (rank-reducing semantics) or setting them to `1` (rank-preserving semantics)
/// (see examples).
/// This convention allows an idiomatic specification and lowering of
/// "scattering multiple N-D slices into the dest tensor".
/// The result type must match the type of the dest tensor.
///
/// Note: in the examples below, we separate out the indexing part of the tensor
/// type by a whitespace for readability purposes.
///
/// Example:
///
/// ```mlir
///     // For each 1x2 triple of coordinates in %indices, insert the
///     // element (i.e. 0-D subset) at the coordinates triple in %dest.
///     //
///     %out = tensor.scatter %source into %dest[%indices]
///         scatter_dims([0, 1, 2]) unique :
///       (tensor<1x2x 1x1x1xf32>, tensor<4x4x4xf32>, tensor<1x2x 3xindex>)
///         -> tensor<4x4x4xf32>
///
///     // Note: source type may be further rank-reduced to tensor<1x2x f32>.
/// ```
///
/// A slice variant is provided to allow specifying insertion of whole tensor
/// slices into the `dest` tensor.
///
/// Example:
///
/// ```mlir
///     // For each 3 singleton of coordinates in %indices, insert the 2-D
///     // slice into %dest[*, %indices[...]:%indices[...] + 1, *] with the
///     // indices corresponding to the scatter_dims attribute specified by
///     // %indices.
///     //
///     %out = tensor.scatter %source into %dest[%indices] scatter_dims([1]) unique :
///       (tensor<3x 4x1x6xf32>, tensor<4x5x6xf32>, tensor<3x 1xindex>)
///         -> tensor<4x5x6xf32>
/// ```
///
/// The dimensions specified in the scatter_dims attribute are ones for which the
/// source tensor has size `1`.
/// I.e. if the dest type is `axbxcxd` and the coordinates are [1, 3], then
/// the source type suffix is `ax1xcx1`.
/// Scatter also allows rank-reducing semantics where the shape `ax1xcx1` can be
/// further simplified to `axc`.
///
/// The elemental type of the indices tensor can be any integer type.
/// In the absence of target-specific or problem specific information the default
/// type one should use is `index`.
///
/// This operation does not support unranked tensors.
///
/// A `unique` unit attribute must be be specified to indicate that the
/// coordinates are statically guaranteed to be unique at runtime. If coordinates
/// are not truly unique at runtime, the behavior is undefined.
///
/// Only full slices are meant to be supported by this op, if one desires
/// partial slices (e.g. strided windows) one should compose this op with other
/// tensor ops (e.g. tensor.insert_slice). This is to avoid a slippery slope of
/// complexity that would make the op unusable in practice.
///
/// At the tensor-level, the index tensor is specified in an AoS form (i.e.
/// coordinate tuple is the most minor). It is the responsibility of further
/// lowerings and bufferization to implement various concrete layouts.
///
/// Note: As currently specified, the operation must lower to an abstraction that
/// performs copies to the output tensor. This is because the buffer type system
/// is currently not rich enough to allow multiple non-contiguous views in the
/// same type. This is visible more clearly in a notional buffer version of the
/// op:
///
/// ```mlir
///     // memref<?x 4xf32> is a contiguous buffer of ?x4 elements, scatter into
///     // random dest slices must copy to the contiguous dest.
///     //
///     some_side_effecting_op_writing_into %source, ...: memref<3x 4xf32>
///     memref.scatter %source into %dest[%indices] scatter_dims([1]) unique :
///       (memref<3x 4xf32>, memref<?x 4xf32>, memref<?x 1xindex>)
///
///     // Nested buffer support in the producing op would allow writing directly
///     // into the dest buffer.
///     %v = some_nested_buffer_view_op %dest[%indices] scatter_dims([1]) unique :
///       memref<? x memref<4xf32>>
///     some_side_effecting_op_writing_into %v, ...: memref<? x memref<4xf32>>
/// ```
#[mlir::op(
    "tensor.scatter",
    asm_name = "scatter",
    format = "$source `into` $dest `[` $indices `]` `scatter_dims` `(` $scatter_dims `)` (`unique` $unique^)? attr-dict `:` functional-type($source $dest $indices, $result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "scatter_dims" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "unique" = C::Unit
    ),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor,
            K::Tensor
        ],
        results = [K::Tensor]
    ),
    types(
        "source" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "dest" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Index
            ]))
        ]),
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    verifier
)]
pub struct ScatterOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[attr(dense = "i64")]
    pub scatter_dims: Attribute<'a>,
    pub unique: bool,
    pub source_ty: Type<'a>,
    pub dest_ty: Type<'a>,
    pub indices_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for ScatterOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if !crate::op::has_crate::Op::prop(self, "unique").as_ref() {
                return {
                    Err("requires 'unique' attribute to be set".into())
                };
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
            input: r#"func.func @gather_scatter(
    %dest : tensor<4x5x6xf32>, %indices: tensor<1x3x2xindex>, %indices_i32: tensor<1x3x2xi32>) {
  %gathered = tensor.gather %dest[%indices_i32] gather_dims([1, 2]) unique:
    (tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<1x3x4x1x1xf32>
  %rank_reduced_gathered = tensor.gather %dest[%indices] gather_dims([1, 2]) unique:
    (tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<1x3x4xf32>

  %scattered = tensor.scatter %gathered into %dest[%indices]
      scatter_dims([1, 2]) unique:
    (tensor<1x3x4x1x1xf32>, tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<4x5x6xf32>
  %rank_reduced_scattered = tensor.scatter %rank_reduced_gathered into %dest[%indices_i32]
      scatter_dims([1, 2]) unique:
    (tensor<1x3x4xf32>, tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<4x5x6xf32>
  return
}
"#,
            custom: r#"module {
  func.func @gather_scatter(%arg0: tensor<4x5x6xf32>, %arg1: tensor<1x3x2xindex>, %arg2: tensor<1x3x2xi32>) {
    %gather = tensor.gather %arg0[%arg2] gather_dims([1, 2]) unique : (tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<1x3x4x1x1xf32>
    %gather_0 = tensor.gather %arg0[%arg1] gather_dims([1, 2]) unique : (tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<1x3x4xf32>
    %scatter = tensor.scatter %gather into %arg0[%arg1] scatter_dims([1, 2]) unique : (tensor<1x3x4x1x1xf32>, tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<4x5x6xf32>
    %scatter_1 = tensor.scatter %gather_0 into %arg0[%arg2] scatter_dims([1, 2]) unique : (tensor<1x3x4xf32>, tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<4x5x6xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x5x6xf32>, tensor<1x3x2xindex>, tensor<1x3x2xi32>) -> (), sym_name = "gather_scatter"}> ({
  ^bb0(%arg0: tensor<4x5x6xf32>, %arg1: tensor<1x3x2xindex>, %arg2: tensor<1x3x2xi32>):
    %0 = "tensor.gather"(%arg0, %arg2) <{gather_dims = array<i64: 1, 2>, unique}> : (tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<1x3x4x1x1xf32>
    %1 = "tensor.gather"(%arg0, %arg1) <{gather_dims = array<i64: 1, 2>, unique}> : (tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<1x3x4xf32>
    %2 = "tensor.scatter"(%0, %arg0, %arg1) <{scatter_dims = array<i64: 1, 2>, unique}> : (tensor<1x3x4x1x1xf32>, tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<4x5x6xf32>
    %3 = "tensor.scatter"(%1, %arg0, %arg2) <{scatter_dims = array<i64: 1, 2>, unique}> : (tensor<1x3x4xf32>, tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<4x5x6xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify scatter_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x5x6xf32>, tensor<1x3x2xindex>, tensor<1x3x2xi32>) -> (), sym_name = "gather_scatter"}> ({
  ^bb0(%arg0: tensor<4x5x6xf32>, %arg1: tensor<1x3x2xindex>, %arg2: tensor<1x3x2xi32>):
    %0 = "tensor.gather"(%arg0, %arg2) <{gather_dims = array<i64: 1, 2>, unique}> : (tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<1x3x4x1x1xf32>
    %1 = "tensor.gather"(%arg0, %arg1) <{gather_dims = array<i64: 1, 2>, unique}> : (tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<1x3x4xf32>
    %2 = "tensor.scatter"(%0, %arg0, %arg1) <{scatter_dims = array<i64: 1, 2>}> : (tensor<1x3x4x1x1xf32>, tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<4x5x6xf32>
    %3 = "tensor.scatter"(%1, %arg0, %arg2) <{scatter_dims = array<i64: 1, 2>, unique}> : (tensor<1x3x4xf32>, tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<4x5x6xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'tensor.scatter' op requires 'unique' attribute to be set"#,
        }
    }
}
