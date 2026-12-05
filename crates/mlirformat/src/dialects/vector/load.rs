#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.load`: reads an n-D slice of memory into an n-D vector
///
/// The 'vector.load' operation reads an n-D slice of memory into an n-D
/// vector. It takes a 'base' memref, an index for each memref dimension and a
/// result vector type as arguments. It returns a value of the result vector
/// type. The 'base' memref and indices determine the start memory address from
/// which to read. Each index provides an offset for each memref dimension
/// based on the element type of the memref. The shape of the result vector
/// type determines the shape of the slice read from the start memory address.
/// The elements along each dimension of the slice are strided by the memref
/// strides. When loading more than 1 element, only unit strides are allowed
/// along the most minor memref dimension. These constraints guarantee that
/// elements read along the first dimension of the slice are contiguous in
/// memory.
///
/// The memref element type can be a scalar or a vector type. If the memref
/// element type is a scalar, it should match the element type of the result
/// vector. If the memref element type is vector, it should match the result
/// vector type.
///
/// Example: 0-D vector load on a scalar memref.
/// ```mlir
/// %result = vector.load %base[%i, %j] : memref<100x100xf32>, vector<f32>
/// ```
///
/// Example: 1-D vector load on a scalar memref.
/// ```mlir
/// %result = vector.load %base[%i, %j] : memref<100x100xf32>, vector<8xf32>
/// ```
///
/// Example: 1-D vector load on a vector memref.
/// ```mlir
/// %result = vector.load %memref[%i, %j] : memref<200x100xvector<8xf32>>, vector<8xf32>
/// ```
///
/// Example:  2-D vector load on a scalar memref.
/// ```mlir
/// %result = vector.load %memref[%i, %j] : memref<200x100xf32>, vector<4x8xf32>
/// ```
///
/// Example:  2-D vector load on a vector memref.
/// ```mlir
/// %result = vector.load %memref[%i, %j] : memref<200x100xvector<4x8xf32>>, vector<4x8xf32>
/// ```
///
/// The memref must have non-negative strides. Negative strides are not supported
/// and will trigger a verification error.
///
/// Representation-wise, the 'vector.load' operation permits out-of-bounds
/// reads. Support and implementation of out-of-bounds vector loads is
/// target-specific. No assumptions should be made on the value of elements
/// loaded out of bounds. Not all targets may support out-of-bounds vector
/// loads.
///
/// Example:  Potential out-of-bound vector load.
/// ```mlir
/// %result = vector.load %memref[%index] : memref<?xf32>, vector<8xf32>
/// ```
///
/// Example:  Explicit out-of-bound vector load.
/// ```mlir
/// %result = vector.load %memref[%c0] : memref<7xf32>, vector<8xf32>
/// ```
///
/// An optional `alignment` attribute allows to specify the byte alignment of the
/// load operation. It must be a positive power of 2. The operation must access
/// memory at an address aligned to this boundary. Violating this requirement
/// triggers immediate undefined behavior.
#[mlir::op(
    "vector.load",
    verifier,
    format = "$base `[` $indices `]` attr-dict `:` type($base) `,` type($result)",
    results(result),
    effects(read(operand = 0)),
    ods("nontemporal" = C::Bool),
    kinds(results = [K::Vector]),
    types(
        "base" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index,
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct LoadOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false", optional)]
    pub nontemporal: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for LoadOp<'a> {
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
        accept load_accept_0 {
            input: r#"func.func @load(%base : memref<200x100xf32>, %i : index, %j : index) -> vector<8xf32> {
  %0 = vector.load %base[%i, %j] : memref<200x100xf32>, vector<8xf32>
  return %0 : vector<8xf32>
}
"#,
            custom: r#"module {
  func.func @load(%arg0: memref<200x100xf32>, %arg1: index, %arg2: index) -> vector<8xf32> {
    %0 = vector.load %arg0[%arg1, %arg2] : memref<200x100xf32>, vector<8xf32>
    return %0 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<200x100xf32>, index, index) -> vector<8xf32>, sym_name = "load"}> ({
  ^bb0(%arg0: memref<200x100xf32>, %arg1: index, %arg2: index):
    %0 = "vector.load"(%arg0, %arg1, %arg2) : (memref<200x100xf32>, index, index) -> vector<8xf32>
    "func.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_accept_1 {
            input: r#"func.func @load_0d(%memref : memref<200x100xf32>, %i : index, %j : index) -> vector<f32> {
  %0 = vector.load %memref[%i, %j] : memref<200x100xf32>, vector<f32>
  return %0 : vector<f32>
}
"#,
            custom: r#"module {
  func.func @load_0d(%arg0: memref<200x100xf32>, %arg1: index, %arg2: index) -> vector<f32> {
    %0 = vector.load %arg0[%arg1, %arg2] : memref<200x100xf32>, vector<f32>
    return %0 : vector<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<200x100xf32>, index, index) -> vector<f32>, sym_name = "load_0d"}> ({
  ^bb0(%arg0: memref<200x100xf32>, %arg1: index, %arg2: index):
    %0 = "vector.load"(%arg0, %arg1, %arg2) : (memref<200x100xf32>, index, index) -> vector<f32>
    "func.return"(%0) : (vector<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_accept_2 {
            input: r#"func.func @load(%memref : memref<200x100xf32>, %i : index, %j : index) -> vector<8xf32> {
  %0 = vector.load %memref[%i, %j] : memref<200x100xf32>, vector<8xf32>
  return %0 : vector<8xf32>
}
"#,
            custom: r#"module {
  func.func @load(%arg0: memref<200x100xf32>, %arg1: index, %arg2: index) -> vector<8xf32> {
    %0 = vector.load %arg0[%arg1, %arg2] : memref<200x100xf32>, vector<8xf32>
    return %0 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<200x100xf32>, index, index) -> vector<8xf32>, sym_name = "load"}> ({
  ^bb0(%arg0: memref<200x100xf32>, %arg1: index, %arg2: index):
    %0 = "vector.load"(%arg0, %arg1, %arg2) : (memref<200x100xf32>, index, index) -> vector<8xf32>
    "func.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_cover_0 {
            input: r#"func.func @vector_load_aligned(%arg0 : memref<4xf32, #spirv.storage_class<StorageBuffer>>) -> vector<4xf32> {
  %idx = arith.constant 0 : index
  %0 = vector.load %arg0[%idx] { alignment = 8 } : memref<4xf32, #spirv.storage_class<StorageBuffer>>, vector<4xf32>
  return %0: vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @vector_load_aligned(%arg0: memref<4xf32, #spirv.storage_class<StorageBuffer>>) -> vector<4xf32> {
    %c0 = arith.constant 0 : index
    %0 = vector.load %arg0[%c0] {alignment = 8 : i64} : memref<4xf32, #spirv.storage_class<StorageBuffer>>, vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4xf32, #spirv.storage_class<StorageBuffer>>) -> vector<4xf32>, sym_name = "vector_load_aligned"}> ({
  ^bb0(%arg0: memref<4xf32, #spirv.storage_class<StorageBuffer>>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "vector.load"(%arg0, %0) <{alignment = 8 : i64}> : (memref<4xf32, #spirv.storage_class<StorageBuffer>>, index) -> vector<4xf32>
    "func.return"(%1) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify load_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<200x100xf32>, index, index) -> vector<8xf32>, sym_name = "load"}> ({
  ^bb0(%arg0: memref<200x100xf32>, %arg1: index, %arg2: index):
    %0 = "vector.load"(%arg0) : (memref<200x100xf32>) -> vector<8xf32>
    "func.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'vector.load' op requires 2 indices"#,
        }
    }
}
