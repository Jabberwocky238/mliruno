#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.store`: writes an n-D vector to an n-D slice of memory
///
/// The 'vector.store' operation writes an n-D vector to an n-D slice of memory.
/// It takes the vector value to be stored, a 'base' memref and an index for
/// each memref dimension. The 'base' memref and indices determine the start
/// memory address from which to write. Each index provides an offset for each
/// memref dimension based on the element type of the memref. The shape of the
/// vector value to store determines the shape of the slice written from the
/// start memory address. The elements along each dimension of the slice are
/// strided by the memref strides. When storing more than 1 element, only unit
/// strides are allowed along the most minor memref dimension. These constraints
/// guarantee that elements written along the first dimension of the slice are
/// contiguous in memory.
///
/// The memref element type can be a scalar or a vector type. If the memref
/// element type is a scalar, it should match the element type of the value
/// to store. If the memref element type is vector, it should match the type
/// of the value to store.
///
/// Example: 0-D vector store on a scalar memref.
/// ```mlir
/// vector.store %valueToStore, %memref[%i, %j] : memref<200x100xf32>, vector<f32>
/// ```
///
/// Example: 1-D vector store on a scalar memref.
/// ```mlir
/// vector.store %valueToStore, %memref[%i, %j] : memref<200x100xf32>, vector<8xf32>
/// ```
///
/// Example: 1-D vector store on a vector memref.
/// ```mlir
/// vector.store %valueToStore, %memref[%i, %j] : memref<200x100xvector<8xf32>>, vector<8xf32>
/// ```
///
/// Example:  2-D vector store on a scalar memref.
/// ```mlir
/// vector.store %valueToStore, %memref[%i, %j] : memref<200x100xf32>, vector<4x8xf32>
/// ```
///
/// Example:  2-D vector store on a vector memref.
/// ```mlir
/// vector.store %valueToStore, %memref[%i, %j] : memref<200x100xvector<4x8xf32>>, vector<4x8xf32>
/// ```
///
/// The memref must have non-negative strides. Negative strides are not supported
/// and will trigger a verification error.
///
/// Representation-wise, the 'vector.store' operation permits out-of-bounds
/// writes. Support and implementation of out-of-bounds vector stores are
/// target-specific. No assumptions should be made on the memory written out of
/// bounds. Not all targets may support out-of-bounds vector stores.
///
/// Example:  Potential out-of-bounds vector store.
/// ```mlir
/// vector.store %valueToStore, %memref[%index] : memref<?xf32>, vector<8xf32>
/// ```
///
/// Example:  Explicit out-of-bounds vector store.
/// ```mlir
/// vector.store %valueToStore, %memref[%c0] : memref<7xf32>, vector<8xf32>
/// ```
///
/// An optional `alignment` attribute allows to specify the byte alignment of the
/// store operation. It must be a positive power of 2. The operation must access
/// memory at an address aligned to this boundary. Violating this requirement
/// triggers immediate undefined behavior.
#[mlir::op(
    "vector.store",
    verifier,
    format = "$valueToStore `,` $base `[` $indices `]` attr-dict `:` type($base) `,` type($valueToStore)",
    effects(write(operand = 1)),
    ods("nontemporal" = C::Bool),
    types(
        "valueToStore" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "base" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index
    )
)]
pub struct StoreOp<'a> {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false", optional)]
    pub nontemporal: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub value_to_store_ty: Type<'a>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for StoreOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some((rank, _)) = crate::op::index_count_mismatch(ssa, op, 1, 2) {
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
        accept store_accept_0 {
            input: r#"func.func @no_store_zero_dim_vector(%vec: vector<f32>,
    %source: memref<64xf32>, %offset: index) {
  vector.store %vec, %source[%offset]
    : memref<64xf32>, vector<f32>
  return
}
"#,
            custom: r#"module {
  func.func @no_store_zero_dim_vector(%arg0: vector<f32>, %arg1: memref<64xf32>, %arg2: index) {
    vector.store %arg0, %arg1[%arg2] : memref<64xf32>, vector<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<f32>, memref<64xf32>, index) -> (), sym_name = "no_store_zero_dim_vector"}> ({
  ^bb0(%arg0: vector<f32>, %arg1: memref<64xf32>, %arg2: index):
    "vector.store"(%arg0, %arg1, %arg2) : (vector<f32>, memref<64xf32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_accept_1 {
            input: r#"func.func @vector_store_2D(%mem: memref<4x4xf16>, %v: vector<4x4xf16>) {
  %c0 = arith.constant 0 : index
  vector.store %v, %mem[%c0, %c0] : memref<4x4xf16>, vector<4x4xf16>
  return
}
"#,
            custom: r#"module {
  func.func @vector_store_2D(%arg0: memref<4x4xf16>, %arg1: vector<4x4xf16>) {
    %c0 = arith.constant 0 : index
    vector.store %arg1, %arg0[%c0, %c0] : memref<4x4xf16>, vector<4x4xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4x4xf16>, vector<4x4xf16>) -> (), sym_name = "vector_store_2D"}> ({
  ^bb0(%arg0: memref<4x4xf16>, %arg1: vector<4x4xf16>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "vector.store"(%arg1, %arg0, %0, %0) : (vector<4x4xf16>, memref<4x4xf16>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_accept_2 {
            input: r#"func.func @cast_away_store_leading_one_dims(%val: vector<1x4xf32>, %base: memref<8x16xf32>, %i: index, %j: index) {
  vector.store %val, %base[%i, %j] : memref<8x16xf32>, vector<1x4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @cast_away_store_leading_one_dims(%arg0: vector<1x4xf32>, %arg1: memref<8x16xf32>, %arg2: index, %arg3: index) {
    vector.store %arg0, %arg1[%arg2, %arg3] : memref<8x16xf32>, vector<1x4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<1x4xf32>, memref<8x16xf32>, index, index) -> (), sym_name = "cast_away_store_leading_one_dims"}> ({
  ^bb0(%arg0: vector<1x4xf32>, %arg1: memref<8x16xf32>, %arg2: index, %arg3: index):
    "vector.store"(%arg0, %arg1, %arg2, %arg3) : (vector<1x4xf32>, memref<8x16xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_0 {
            input: r#"func.func @vector_store_aligned(%arg0 : memref<4xf32, #spirv.storage_class<StorageBuffer>>, %arg1 : vector<4xf32>) {
  %idx = arith.constant 0 : index
  vector.store %arg1, %arg0[%idx] { alignment = 8 } : memref<4xf32, #spirv.storage_class<StorageBuffer>>, vector<4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @vector_store_aligned(%arg0: memref<4xf32, #spirv.storage_class<StorageBuffer>>, %arg1: vector<4xf32>) {
    %c0 = arith.constant 0 : index
    vector.store %arg1, %arg0[%c0] {alignment = 8 : i64} : memref<4xf32, #spirv.storage_class<StorageBuffer>>, vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4xf32, #spirv.storage_class<StorageBuffer>>, vector<4xf32>) -> (), sym_name = "vector_store_aligned"}> ({
  ^bb0(%arg0: memref<4xf32, #spirv.storage_class<StorageBuffer>>, %arg1: vector<4xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "vector.store"(%arg1, %arg0, %0) <{alignment = 8 : i64}> : (vector<4xf32>, memref<4xf32, #spirv.storage_class<StorageBuffer>>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify store_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<f32>, memref<64xf32>, index) -> (), sym_name = "no_store_zero_dim_vector"}> ({
  ^bb0(%arg0: vector<f32>, %arg1: memref<64xf32>, %arg2: index):
    "vector.store"(%arg0, %arg1) : (vector<f32>, memref<64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'vector.store' op requires 1 indices"#,
        }
    }
}
