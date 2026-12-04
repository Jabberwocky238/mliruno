#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.store`: store operation
///
/// The `store` op stores an element into a memref at the specified indices.
///
/// The number of indices must match the rank of the memref. The indices must
/// be in-bounds: `0 <= idx < dim_size`.
///
/// Lowerings of `memref.store` may emit no-wrap flags on
/// `llvm.getelementptr` when converting to LLVM. The `inbounds` flag is
/// always emitted (valid since indices are guaranteed in-bounds) and causes
/// undefined behavior if that precondition is violated. The `nuw` flag is
/// emitted only when all strides of the memref are statically non-negative;
/// with negative strides, `nuw` would propagate to intermediate `mul`
/// operations and cause unsigned overflow (poison) even for in-bounds
/// indices.
///
/// A set `nontemporal` attribute indicates that this store is not expected to
/// be reused in the cache. For details, refer to the
/// [LLVM store instruction](https://llvm.org/docs/LangRef.html#store-instruction).
///
/// An optional `alignment` attribute allows to specify the byte alignment of the
/// store operation. It must be a positive power of 2. The operation must access
/// memory at an address aligned to this boundary. Violations may lead to
/// architecture-specific faults or performance penalties.
/// A value of 0 indicates no specific alignment requirement.
/// Example:
///
/// ```mlir
/// memref.store %val, %A[%a, %b] : memref<8x?xi32, #layout, memspace0>
/// ```
#[mlir::op(
    "memref.store",
    format = "$value `,` $memref `[` $indices `]` attr-dict `:` type($memref)",
    traits(MemRefsNormalizable),
    effects(write(operand = 1)),
    ods("nontemporal" = C::Bool),
    types(
        "value" = Tp::Not(&Tp::Token),
        "memref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index
    ),
    matches("type of 'value' matches element type of 'memref'" = With(
        "memref",
        "value",
        Xf::Elem
    ))
)]
pub struct StoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false", optional)]
    pub nontemporal: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    #[dtype(el = memref_ty)]
    pub value_ty: Type<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept store_accept_0 {
            input: r#"func.func @zero_d_store(%arg0: memref<f32>, %arg1: f32) {
  memref.store %arg1, %arg0[] : memref<f32>
  return
}
"#,
            custom: r#"module {
  func.func @zero_d_store(%arg0: memref<f32>, %arg1: f32) {
    memref.store %arg1, %arg0[] : memref<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, f32) -> (), sym_name = "zero_d_store"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: f32):
    "memref.store"(%arg1, %arg0) : (f32, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_accept_1 {
            input: r#"func.func @empty_else(%cond: i1, %v : memref<i1>) {
  scf.if %cond {
    memref.store %cond, %v[] : memref<i1>
  } else {
  }
  return
}
"#,
            custom: r#"module {
  func.func @empty_else(%arg0: i1, %arg1: memref<i1>) {
    scf.if %arg0 {
      memref.store %arg0, %arg1[] : memref<i1>
    } else {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, memref<i1>) -> (), sym_name = "empty_else"}> ({
  ^bb0(%arg0: i1, %arg1: memref<i1>):
    "scf.if"(%arg0) ({
      "memref.store"(%arg0, %arg1) : (i1, memref<i1>) -> ()
      "scf.yield"() : () -> ()
    }, {
      "scf.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_accept_2 {
            input: r#"func.func @rank_zero_memref_store(%arg0: i4) -> () {
  %0 = memref.alloc() : memref<i4>
  memref.store %arg0, %0[] : memref<i4>
  return
}
"#,
            custom: r#"module {
  func.func @rank_zero_memref_store(%arg0: i4) {
    %alloc = memref.alloc() : memref<i4>
    memref.store %arg0, %alloc[] : memref<i4>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i4) -> (), sym_name = "rank_zero_memref_store"}> ({
  ^bb0(%arg0: i4):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i4>
    "memref.store"(%arg0, %0) : (i4, memref<i4>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_0 {
            input: r#"func.func @memref_store(%buff : memref<4x8xf32>, %v : f32, %i: index, %j: index) {
  
  memref.store %v, %buff[%i, %j] : memref<4x8xf32>
  return
}
"#,
            custom: r#"module {
  func.func @memref_store(%arg0: memref<4x8xf32>, %arg1: f32, %arg2: index, %arg3: index) {
    memref.store %arg1, %arg0[%arg2, %arg3] : memref<4x8xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4x8xf32>, f32, index, index) -> (), sym_name = "memref_store"}> ({
  ^bb0(%arg0: memref<4x8xf32>, %arg1: f32, %arg2: index, %arg3: index):
    "memref.store"(%arg1, %arg0, %arg2, %arg3) : (f32, memref<4x8xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_1 {
            input: r#"func.func @store_with_alignment(%arg0 : memref<32xf32>, %arg1 : f32, %arg2 : index) {
  memref.store %arg1, %arg0[%arg2] {alignment = 32} : memref<32xf32>
  func.return
}
"#,
            custom: r#"module {
  func.func @store_with_alignment(%arg0: memref<32xf32>, %arg1: f32, %arg2: index) {
    memref.store %arg1, %arg0[%arg2] {alignment = 32 : i64} : memref<32xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<32xf32>, f32, index) -> (), sym_name = "store_with_alignment"}> ({
  ^bb0(%arg0: memref<32xf32>, %arg1: f32, %arg2: index):
    "memref.store"(%arg1, %arg0, %arg2) <{alignment = 32 : i64}> : (f32, memref<32xf32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
