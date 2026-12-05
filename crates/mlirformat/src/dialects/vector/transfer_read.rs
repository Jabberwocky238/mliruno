#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.transfer_read`: Reads a supervector from memory into an SSA vector value.
///
/// The `vector.transfer_read` op performs a read from a slice within a
/// [MemRef](../LangRef.md#memref-type) or a Ranked
/// [Tensor](../LangRef.md#tensor-type) supplied as its first operand
/// into a [vector](../LangRef.md#vector-type) of the same base elemental type.
///
/// A memref/tensor operand with vector element type, must have its vector
/// element type match a suffix (shape and element type) of the vector (e.g.
/// memref<3x2x6x4x3xf32>, vector<1x1x4x3xf32>).
///
/// The slice is further defined by a full-rank index within the MemRef/Tensor,
/// supplied as the operands `[1 .. 1 + rank(memref/tensor))` that defines the
/// starting point of the transfer (e.g. `%A[%i0, %i1, %i2]`).
///
/// The permutation_map [attribute](../LangRef.md#attributes) is an
/// [affine-map](Affine.md#affine-maps) which specifies the transposition on the
/// slice to match the vector shape. The permutation map may be implicit and
/// omitted from parsing and printing if it is the canonical minor identity map
/// (i.e. if it does not permute or broadcast any dimension).
///
/// The size of the slice is specified by the size of the vector, given as the
/// return type.
///
/// An SSA value `padding` of the same elemental type as the MemRef/Tensor is
/// provided to specify a fallback value in the case of out-of-bounds accesses
/// and/or masking.
///
/// An optional SSA value `mask` may be specified to mask out elements read from
/// the MemRef/Tensor. The `mask` type is an `i1` vector with a shape that
/// matches how elements are read from the MemRef/Tensor, *before* any
/// permutation or broadcasting. Elements whose corresponding mask element is
/// `0` are masked out and replaced with `padding`.
///
/// For every vector dimension, the boolean array attribute `in_bounds`
/// specifies if the transfer is guaranteed to be within the source bounds. If
/// set to "false", accesses (including the starting point) may run
/// out-of-bounds along the respective vector dimension as the index increases.
/// Non-vector dimensions *must* always be in-bounds. The `in_bounds` array
/// length has to be equal to the vector rank. This attribute has a default
/// value: `false` (i.e. "out-of-bounds"). When skipped in the textual IR, the
/// default value is assumed. Similarly, the OP printer will omit this
/// attribute when all dimensions are out-of-bounds (i.e. the default value is
/// used).
///
/// A `vector.transfer_read` can be lowered to a simple load if all dimensions
/// are specified to be within bounds and no `mask` was specified.
///
/// This operation is called 'read' by opposition to 'load' because the
/// super-vector granularity is generally not representable with a single
/// hardware register. A `vector.transfer_read` is thus a mid-level abstraction
/// that supports super-vectorization with non-effecting padding for full-tile
/// only operations.
///
/// More precisely, let's dive deeper into the permutation_map for the following
/// MLIR:
///
/// ```mlir
/// vector.transfer_read %A[%expr1, %expr2, %expr3, %expr4]
///   { permutation_map : (d0,d1,d2,d3) -> (d2,0,d0) } :
///   memref<?x?x?x?xf32>, vector<3x4x5xf32>
/// ```
///
/// This operation always reads a slice starting at `%A[%expr1, %expr2, %expr3,
/// %expr4]`. The size of the slice can be inferred from the resulting vector
/// shape and walking back through the permutation map: 3 along d2 and 5 along
/// d0, so the slice is: `%A[%expr1 : %expr1 + 5, %expr2, %expr3:%expr3 + 3, %expr4]`
///
/// That slice needs to be read into a `vector<3x4x5xf32>`. Since the
/// permutation map is not full rank, there must be a broadcast along vector
/// dimension `1`.
///
/// A notional lowering of vector.transfer_read could generate code resembling:
///
/// ```mlir
/// // %expr1, %expr2, %expr3, %expr4 defined before this point
/// // alloc a temporary buffer for performing the "gather" of the slice.
/// %tmp = memref.alloc() : memref<vector<3x4x5xf32>>
/// for %i = 0 to 3 {
///   affine.for %j = 0 to 4 {
///     affine.for %k = 0 to 5 {
///       // Note that this load does not involve %j.
///       %a = load %A[%expr1 + %k, %expr2, %expr3 + %i, %expr4] : memref<?x?x?x?xf32>
///       // Update the temporary gathered slice with the individual element
///       %slice = memref.load %tmp : memref<vector<3x4x5xf32>> -> vector<3x4x5xf32>
///       %updated = vector.insert %a, %slice[%i, %j, %k] : f32 into vector<3x4x5xf32>
///       memref.store %updated, %tmp : memref<vector<3x4x5xf32>>
/// }}}
/// // At this point we gathered the elements from the original
/// // memref into the desired vector layout, stored in the `%tmp` allocation.
/// %vec = memref.load %tmp : memref<vector<3x4x5xf32>> -> vector<3x4x5xf32>
/// ```
///
/// On a GPU one could then map `i`, `j`, `k` to blocks and threads. Notice that
/// the temporary storage footprint could conceptually be only `3 * 5` values but
/// `3 * 4 * 5` values are actually transferred between `%A` and `%tmp`.
///
/// Alternatively, if a notional vector broadcast operation were available, we
/// could avoid the loop on `%j` and the lowered code would resemble:
///
/// ```mlir
/// // %expr1, %expr2, %expr3, %expr4 defined before this point
/// %tmp = memref.alloc() : memref<vector<3x4x5xf32>>
/// for %i = 0 to 3 {
///   affine.for %k = 0 to 5 {
///     %a = load %A[%expr1 + %k, %expr2, %expr3 + %i, %expr4] : memref<?x?x?x?xf32>
///     %slice = memref.load %tmp : memref<vector<3x4x5xf32>> -> vector<3x4x5xf32>
///     // Here we only store to the first element in dimension one
///     %updated = vector.insert %a, %slice[%i, 0, %k] : f32 into vector<3x4x5xf32>
///     memref.store %updated, %tmp : memref<vector<3x4x5xf32>>
/// }}
/// // At this point we gathered the elements from the original
/// // memref into the desired vector layout, stored in the `%tmp` allocation.
/// // However we haven't replicated them alongside the first dimension, we need
/// // to broadcast now.
/// %partialVec = load %tmp : memref<vector<3x4x5xf32>> -> vector<3x4x5xf32>
/// %vec = broadcast %tmpvec, 1 : vector<3x4x5xf32>
/// ```
///
/// where `broadcast` broadcasts from element 0 to all others along the
/// specified dimension. This time, the number of loaded element is `3 * 5`
/// values.
/// An additional `1` broadcast is required. On a GPU this broadcast could be
/// implemented using a warp-shuffle if loop `j` were mapped to `threadIdx.x`.
///
/// Syntax
/// ```text
/// operation ::= ssa-id `=` `vector.transfer_read` ssa-use-list
///   `{` attribute-entry `} :` memref-type `,` vector-type
/// ```
///
/// Example:
///
/// ```mlir
/// // Read the slice `%A[%i0, %i1:%i1+256, %i2:%i2+32]` into vector<32x256xf32>
/// // and pad with %f0 to handle the boundary case:
/// %f0 = arith.constant 0.0f : f32
/// affine.for %i0 = 0 to %0 {
///   affine.for %i1 = 0 to %1 step 256 {
///     affine.for %i2 = 0 to %2 step 32 {
///       %v = vector.transfer_read %A[%i0, %i1, %i2], (%f0)
///            {permutation_map: (d0, d1, d2) -> (d2, d1)} :
///            memref<?x?x?xf32>, vector<32x256xf32>
/// }}}
///
/// // or equivalently (rewrite with vector.transpose)
/// %f0 = arith.constant 0.0f : f32
/// affine.for %i0 = 0 to %0 {
///   affine.for %i1 = 0 to %1 step 256 {
///     affine.for %i2 = 0 to %2 step 32 {
///       %v0 = vector.transfer_read %A[%i0, %i1, %i2], (%f0)
///            {permutation_map: (d0, d1, d2) -> (d1, d2)} :
///            memref<?x?x?xf32>, vector<256x32xf32>
///       %v = vector.transpose %v0, [1, 0] :
///           vector<256x32xf32> to vector<32x256f32>
/// }}}
///
/// // Read the slice `%A[%i0, %i1]` (i.e. the element `%A[%i0, %i1]`) into
/// // vector<128xf32>. The underlying implementation will require a 1-D vector
/// // broadcast:
/// affine.for %i0 = 0 to %0 {
///   affine.for %i1 = 0 to %1 {
///     %3 = vector.transfer_read %A[%i0, %i1]
///          {permutation_map: (d0, d1) -> (0)} :
///          memref<?x?xf32>, vector<128xf32>
///   }
/// }
///
/// // Read from a memref with vector element type.
/// %4 = vector.transfer_read %arg1[%c3, %c3], %vf0
///   {permutation_map = (d0, d1)->(d0, d1)}
///     : memref<?x?xvector<4x3xf32>>, vector<1x1x4x3xf32>
///
/// // Read from a tensor with vector element type.
/// %4 = vector.transfer_read %arg1[%c3, %c3], %vf0
///   {permutation_map = (d0, d1)->(d0, d1)}
///     : tensor<?x?xvector<4x3xf32>>, vector<1x1x4x3xf32>
///
/// // Special encoding for 0-d transfer with 0-d tensor/memref, vector shape
/// // {1} and permutation_map () -> (0).
/// %0 = vector.transfer_read %arg0[], %f0 {permutation_map = affine_map<()->(0)>} :
///   tensor<f32>, vector<1xf32>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "vector.transfer_read",
    custom,
    results(vector),
    traits(
        AttrSizedOperandSegments,
        ConditionallySpeculatable
    ),
    effects(custom),
    kinds(results = [K::Vector]),
    types(
        "base" = Tp::And(&[
            Tp::Shaped,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index,
        "padding" = Tp::Not(&Tp::Token),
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
        "vector" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct TransferReadOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(padding_ty)]
    pub padding: ValueId,
    #[slot(mask_ty)]
    pub mask: Vec<ValueId>,
    pub permutation_map: Attribute<'a>,
    pub in_bounds: Attribute<'a>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub padding_ty: Type<'a>,
    pub mask_ty: Vec<Type<'a>>,
    pub vector: Type<'a>,
}

/// `vector.transfer_read %src[%i, %j], %pad[, %mask] {..} : memref<..>, vector<..>`
impl<'a> crate::Parse<'a> for TransferReadOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let base = p.value()?;
        p.expect("[")?;
        let indices = p.list("]", |p| p.value())?;
        p.expect(",")?;
        let padding = p.value()?;
        let mask = if p.eat(",") { Some(p.value()?) } else { None };
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let base_ty = p.ty()?;
        p.expect(",")?;
        let vector = p.ty()?;
        let map = transfer_props(p, &mut dict, &base_ty, &vector)?;
        let Some(padding_ty) = base_ty.shaped().map(|s| (*s.elem).clone()) else { return p.err("a shaped source") };
        let mask_ty = match mask {
            Some(_) => match mask_type(&vector, &map) {
                Some(t) => alloc::vec![t],
                None => return p.err("a mask type"),
            },
            None => alloc::vec::Vec::new(),
        };
        let mut op = TransferReadOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = TransferReadOpParts { base, indices, padding, mask: mask.into_iter().collect(), base_ty, indices_ty: crate::Type::Index, padding_ty, mask_ty, vector };
        Ok((op, TransferReadOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for TransferReadOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = TransferReadOp::parts(p.ssa(), op);
        let Some(attrs) = transfer_shown(p, op, &self.permutation_map, &self.in_bounds, &parts.base_ty, &parts.vector) else { return p.generic(op) };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(parts.base)?;
        p.write_char('[')?;
        p.values(&parts.indices, ", ")?;
        p.write_str("], ")?;
        p.value(parts.padding)?;
        for v in &parts.mask {
            p.write_str(", ")?;
            p.value(*v)?;
        }
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : {}, {}", parts.base_ty, parts.vector)
    }
}


impl<'a> crate::ConditionallySpeculatable<'a> for TransferReadOp<'a> {
    /// `TransferReadOp::getSpeculatability` (VectorOps.cpp): of pure tensor semantics (a tensor base)
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        if matches!(ssa.value_type(TransferReadOp::base(ssa, op)), mlircontext::Type::Shaped(s) if s.kind == mlircontext::ShapedKind::Tensor) { crate::Speculatability::Speculatable } else { crate::Speculatability::NotSpeculatable }
    }
}

impl<'a> crate::MemoryEffectOpInterface<'a> for TransferReadOp<'a> {
    /// `TransferReadOp::getEffects` (VectorOps.cpp): a read of its base where it is a memref, none
    /// of a tensor
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        let base = TransferReadOp::base(ssa, op);
        match ssa.value_type(base) {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => alloc::vec![crate::EffectInstance::on(mlircontext::EffectKind::Read, Some(base))],
            _ => alloc::vec::Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept transfer_read_accept_0 {
            input: r#"func.func @negative_size1_rank0(%m: memref<4xf32>, %i: index, %pad: f32) -> vector<f32> {
  %v = vector.transfer_read %m[%i], %pad : memref<4xf32>, vector<f32>
  return %v : vector<f32>
}
"#,
            custom: r#"module {
  func.func @negative_size1_rank0(%arg0: memref<4xf32>, %arg1: index, %arg2: f32) -> vector<f32> {
    %0 = vector.transfer_read %arg0[%arg1], %arg2 : memref<4xf32>, vector<f32>
    return %0 : vector<f32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<4xf32>, index, f32) -> vector<f32>, sym_name = "negative_size1_rank0"}> ({
  ^bb0(%arg0: memref<4xf32>, %arg1: index, %arg2: f32):
    %0 = "vector.transfer_read"(%arg0, %arg1, %arg2) <{in_bounds = [], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<4xf32>, index, f32) -> vector<f32>
    "func.return"(%0) : (vector<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transfer_read_accept_1 {
            input: r#"func.func @transfer_read_0d(
    %mem : memref<i8>) -> vector<i8> {

  %cst = arith.constant 0 : i8
  %res = vector.transfer_read %mem[], %cst : memref<i8>, vector<i8>
  return %res : vector<i8>
}
"#,
            custom: r#"module {
  func.func @transfer_read_0d(%arg0: memref<i8>) -> vector<i8> {
    %c0_i8 = arith.constant 0 : i8
    %0 = vector.transfer_read %arg0[], %c0_i8 : memref<i8>, vector<i8>
    return %0 : vector<i8>
  }
}

"#,
            generic: r#"#map = affine_map<() -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<i8>) -> vector<i8>, sym_name = "transfer_read_0d"}> ({
  ^bb0(%arg0: memref<i8>):
    %0 = "arith.constant"() <{value = 0 : i8}> : () -> i8
    %1 = "vector.transfer_read"(%arg0, %0) <{in_bounds = [], operandSegmentSizes = array<i32: 1, 0, 1, 0>, permutation_map = #map}> : (memref<i8>, i8) -> vector<i8>
    "func.return"(%1) : (vector<i8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transfer_read_accept_2 {
            input: r#"gpu.module @xevm_module {
gpu.func @load_0D_memref_unsupported(%source: memref<f16>) -> vector<f16> {
  %c0 = arith.constant 0.0 : f16
  %0 = vector.transfer_read %source[], %c0 : memref<f16>, vector<f16>
  gpu.return %0 : vector<f16>
}


}
"#,
            custom: r#"module {
  gpu.module @xevm_module {
    gpu.func @load_0D_memref_unsupported(%arg0: memref<f16>) -> vector<f16> {
      %cst = arith.constant 0.000000e+00 : f16
      %0 = vector.transfer_read %arg0[], %cst : memref<f16>, vector<f16>
      gpu.return %0 : vector<f16>
    }
  }
}

"#,
            generic: r#"#map = affine_map<() -> ()>
"builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = (memref<f16>) -> vector<f16>}> ({
    ^bb0(%arg0: memref<f16>):
      %0 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
      %1 = "vector.transfer_read"(%arg0, %0) <{in_bounds = [], operandSegmentSizes = array<i32: 1, 0, 1, 0>, permutation_map = #map}> : (memref<f16>, f16) -> vector<f16>
      "gpu.return"(%1) : (vector<f16>) -> ()
    }) {sym_name = "load_0D_memref_unsupported"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify transfer_read_cover_0 {
            input: r#"#map = affine_map<(d0) -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<4xf32>, index, f32) -> vector<f32>, sym_name = "negative_size1_rank0"}> ({
  ^bb0(%arg0: memref<4xf32>, %arg1: index, %arg2: f32):
    %0 = "vector.transfer_read"(%arg0, %arg1, %arg2, %arg0) <{in_bounds = [], operandSegmentSizes = array<i32: 1, 1, 1, 1>, permutation_map = #map}> : (memref<4xf32>, index, f32, memref<4xf32>) -> vector<f32>
    "func.return"(%0) : (vector<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'vector.transfer_read' op operand #3 must be vector of 1-bit signless integer values, but got 'memref<4xf32>'"#,
        }
    }
}
