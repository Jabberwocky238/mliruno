#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.transfer_write`: The vector.transfer_write op writes a supervector to memory.
///
/// The `vector.transfer_write` op performs a write from a
/// [vector](../LangRef.md#vector-type), supplied as its first operand, into a
/// slice within a [MemRef](../LangRef.md#memref-type) or a Ranked
/// [Tensor](../LangRef.md#tensor-type) of the same base elemental type,
/// supplied as its second operand.
///
/// A vector memref/tensor operand must have its vector element type match a
/// suffix (shape and element type) of the vector (e.g. memref<3x2x6x4x3xf32>,
/// vector<1x1x4x3xf32>). If the operand is a tensor, the operation returns a
/// new tensor of the same type.
///
/// The slice is further defined by a full-rank index within the MemRef/Tensor,
/// supplied as the operands `[2 .. 2 + rank(memref/tensor))` that defines the
/// starting point of the transfer (e.g. `%A[%i0, %i1, %i2, %i3]`).
///
/// The permutation_map [attribute](../LangRef.md#attributes) is an
/// [affine-map](Affine.md#affine-maps) which specifies the transposition on the
/// slice to match the vector shape. The permutation map may be implicit and
/// omitted from parsing and printing if it is the canonical minor identity map
/// (i.e. if it does not permute any dimension). In contrast to `transfer_read`,
/// write ops cannot have broadcast dimensions.
///
/// The size of the slice is specified by the size of the vector.
///
/// An optional SSA value `mask` may be specified to mask out elements written
/// to the MemRef/Tensor. The `mask` type is an `i1` vector with a shape that
/// matches how elements are written into the MemRef/Tensor, *after* applying
/// any permutation. Elements whose corresponding mask element is `0` are
/// masked out.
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
///  A `vector.transfer_write` can be lowered to a simple store if all
///  dimensions are specified to be within bounds and no `mask` was specified.
///
/// This operation is called 'write' by opposition to 'store' because the
/// super-vector granularity is generally not representable with a single
/// hardware register. A `vector.transfer_write` is thus a
/// mid-level abstraction that supports super-vectorization with non-effecting
/// padding for full-tile-only code. It is the responsibility of
/// `vector.transfer_write`'s implementation to ensure the memory writes are
/// valid. Different lowerings may be pertinent depending on the hardware
/// support.
///
/// Example:
///
/// ```mlir
/// // write vector<16x32x64xf32> into the slice
/// //   `%A[%i0, %i1:%i1+32, %i2:%i2+64, %i3:%i3+16]`:
/// for %i0 = 0 to %0 {
///   affine.for %i1 = 0 to %1 step 32 {
///     affine.for %i2 = 0 to %2 step 64 {
///       affine.for %i3 = 0 to %3 step 16 {
///         %val = `ssa-value` : vector<16x32x64xf32>
///         vector.transfer_write %val, %A[%i0, %i1, %i2, %i3]
///           {permutation_map: (d0, d1, d2, d3) -> (d3, d1, d2)} :
///           vector<16x32x64xf32>, memref<?x?x?x?xf32>
/// }}}}
///
/// // or equivalently (rewrite with vector.transpose)
/// for %i0 = 0 to %0 {
///   affine.for %i1 = 0 to %1 step 32 {
///     affine.for %i2 = 0 to %2 step 64 {
///       affine.for %i3 = 0 to %3 step 16 {
///         %val = `ssa-value` : vector<16x32x64xf32>
///         %valt = vector.transpose %val, [1, 2, 0] :
///               vector<16x32x64xf32> -> vector<32x64x16xf32>
///         vector.transfer_write %valt, %A[%i0, %i1, %i2, %i3]
///           {permutation_map: (d0, d1, d2, d3) -> (d1, d2, d3)} :
///           vector<32x64x16xf32>, memref<?x?x?x?xf32>
/// }}}}
///
/// // write to a memref with vector element type.
/// vector.transfer_write %4, %arg1[%c3, %c3]
///   {permutation_map = (d0, d1)->(d0, d1)}
///     : vector<1x1x4x3xf32>, memref<?x?xvector<4x3xf32>>
///
/// // return a tensor where the vector is inserted into the source tensor.
/// %5 = vector.transfer_write %4, %arg1[%c3, %c3]
///   {permutation_map = (d0, d1)->(d0, d1)}
///     : vector<1x1x4x3xf32>, tensor<?x?xvector<4x3xf32>>
///
/// // Special encoding for 0-d transfer with 0-d tensor/memref, vector shape
/// // {1} and permutation_map () -> (0).
/// %1 = vector.transfer_write %0, %arg0[] {permutation_map = affine_map<()->(0)>} :
///   vector<1xf32>, tensor<f32>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "vector.transfer_write",
    custom,
    results(result),
    traits(
        AttrSizedOperandSegments,
        ConditionallySpeculatable
    ),
    effects(custom),
    types(
        "valueToStore" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "base" = Tp::And(&[
            Tp::Shaped,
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
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct TransferWriteOp<'a> {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(mask_ty)]
    pub mask: Vec<ValueId>,
    pub permutation_map: Attribute<'a>,
    pub in_bounds: Attribute<'a>,
    pub value_to_store_ty: Type<'a>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub mask_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

/// `vector.transfer_write %v, %dst[%i, %j][, %mask] {..} : vector<..>, memref<..>`
impl<'a> crate::Parse<'a> for TransferWriteOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let value_to_store = p.value()?;
        p.expect(",")?;
        let base = p.value()?;
        p.expect("[")?;
        let indices = p.list("]", |p| p.value())?;
        let mask = if p.eat(",") { Some(p.value()?) } else { None };
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let value_to_store_ty = p.ty()?;
        p.expect(",")?;
        let base_ty = p.ty()?;
        let map = transfer_props(p, &mut dict, &base_ty, &value_to_store_ty)?;
        let mask_ty = match mask {
            Some(_) => match mask_type(&value_to_store_ty, &map) {
                Some(t) => alloc::vec![t],
                None => return p.err("a mask type"),
            },
            None => alloc::vec::Vec::new(),
        };
        // a tensor written is the result
        let result = match base_ty.shaped() {
            Some(crate::Shaped { kind: crate::ShapedKind::Tensor, .. }) => alloc::vec![base_ty.clone()],
            _ => alloc::vec::Vec::new(),
        };
        let mut op = TransferWriteOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = TransferWriteOpParts { value_to_store, base, indices, mask: mask.into_iter().collect(), value_to_store_ty, base_ty, indices_ty: crate::Type::Index, mask_ty, result };
        Ok((op, TransferWriteOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for TransferWriteOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = TransferWriteOp::parts(p.ssa(), op);
        let Some(attrs) = transfer_shown(p, op, &self.permutation_map, &self.in_bounds, &parts.base_ty, &parts.value_to_store_ty) else { return p.generic(op) };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(parts.value_to_store)?;
        p.write_str(", ")?;
        p.value(parts.base)?;
        p.write_char('[')?;
        p.values(&parts.indices, ", ")?;
        p.write_char(']')?;
        for v in &parts.mask {
            p.write_str(", ")?;
            p.value(*v)?;
        }
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : {}, {}", parts.value_to_store_ty, parts.base_ty)
    }
}


impl<'a> crate::ConditionallySpeculatable<'a> for TransferWriteOp<'a> {
    /// `TransferWriteOp::getSpeculatability` (VectorOps.cpp): of pure tensor semantics (a tensor base)
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        if matches!(ssa.value_type(TransferWriteOp::base(ssa, op)), mlircontext::Type::Shaped(s) if s.kind == mlircontext::ShapedKind::Tensor) { crate::Speculatability::Speculatable } else { crate::Speculatability::NotSpeculatable }
    }
}

impl<'a> crate::MemoryEffectOpInterface<'a> for TransferWriteOp<'a> {
    /// `TransferWriteOp::getEffects` (VectorOps.cpp): a write of its base where it is a memref,
    /// none of a tensor
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        let base = TransferWriteOp::base(ssa, op);
        match ssa.value_type(base) {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => alloc::vec![crate::EffectInstance::on(mlircontext::EffectKind::Write, Some(base))],
            _ => alloc::vec::Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept transfer_write_accept_0 {
            input: r#"func.func @transfer_write_0d(
    %mem : memref<i8>,
    %vec : vector<i8>) {

  vector.transfer_write %vec, %mem[] : vector<i8>, memref<i8>
  return
}
"#,
            custom: r#"module {
  func.func @transfer_write_0d(%arg0: memref<i8>, %arg1: vector<i8>) {
    vector.transfer_write %arg1, %arg0[] : vector<i8>, memref<i8>
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<i8>, vector<i8>) -> (), sym_name = "transfer_write_0d"}> ({
  ^bb0(%arg0: memref<i8>, %arg1: vector<i8>):
    "vector.transfer_write"(%arg1, %arg0) <{in_bounds = [], operandSegmentSizes = array<i32: 1, 1, 0, 0>, permutation_map = #map}> : (vector<i8>, memref<i8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transfer_write_accept_1 {
            input: r#"func.func @transfer_write_progressive(%A : memref<?x?xf32>, %base: index, %vec: vector<3x15xf32>) {


  vector.transfer_write %vec, %A[%base, %base] :
    vector<3x15xf32>, memref<?x?xf32>
  return
}
"#,
            custom: r#"module {
  func.func @transfer_write_progressive(%arg0: memref<?x?xf32>, %arg1: index, %arg2: vector<3x15xf32>) {
    vector.transfer_write %arg2, %arg0[%arg1, %arg1] : vector<3x15xf32>, memref<?x?xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf32>, index, vector<3x15xf32>) -> (), sym_name = "transfer_write_progressive"}> ({
  ^bb0(%arg0: memref<?x?xf32>, %arg1: index, %arg2: vector<3x15xf32>):
    "vector.transfer_write"(%arg2, %arg0, %arg1, %arg1) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<3x15xf32>, memref<?x?xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transfer_write_accept_2 {
            input: r#"func.func @transfer_write_unroll_dynamic_index(%mem : memref<4x4xf32>, %vec : vector<4x2xf32>, %idx : index) {
  vector.transfer_write %vec, %mem[%idx, %idx] : vector<4x2xf32>, memref<4x4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @transfer_write_unroll_dynamic_index(%arg0: memref<4x4xf32>, %arg1: vector<4x2xf32>, %arg2: index) {
    vector.transfer_write %arg1, %arg0[%arg2, %arg2] : vector<4x2xf32>, memref<4x4xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<4x4xf32>, vector<4x2xf32>, index) -> (), sym_name = "transfer_write_unroll_dynamic_index"}> ({
  ^bb0(%arg0: memref<4x4xf32>, %arg1: vector<4x2xf32>, %arg2: index):
    "vector.transfer_write"(%arg1, %arg0, %arg2, %arg2) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<4x2xf32>, memref<4x4xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transfer_write_cover_0 {
            input: r#"func.func @return_tensor(%A : tensor<?xf32>, %v : vector<4xf32>) -> (tensor<?xf32>) {
  %c0 = arith.constant 0 : index

  %0 = vector.transfer_write %v, %A[%c0] : vector<4xf32>, tensor<?xf32>

  return %0 : tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @return_tensor(%arg0: tensor<?xf32>, %arg1: vector<4xf32>) -> tensor<?xf32> {
    %c0 = arith.constant 0 : index
    %0 = vector.transfer_write %arg1, %arg0[%c0] : vector<4xf32>, tensor<?xf32>
    return %0 : tensor<?xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf32>, vector<4xf32>) -> tensor<?xf32>, sym_name = "return_tensor"}> ({
  ^bb0(%arg0: tensor<?xf32>, %arg1: vector<4xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "vector.transfer_write"(%arg1, %arg0, %0) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<4xf32>, tensor<?xf32>, index) -> tensor<?xf32>
    "func.return"(%1) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify transfer_write_cover_1 {
            input: r#"#map = affine_map<() -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<i8>, vector<i8>) -> (), sym_name = "transfer_write_0d"}> ({
  ^bb0(%arg0: memref<i8>, %arg1: vector<i8>):
    "vector.transfer_write"(%arg1, %arg0, %arg0) <{in_bounds = [], operandSegmentSizes = array<i32: 1, 1, 0, 1>, permutation_map = #map}> : (vector<i8>, memref<i8>, memref<i8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'vector.transfer_write' op operand #2 must be vector of 1-bit signless integer values, but got 'memref<i8>'"#,
        }
    }
}
