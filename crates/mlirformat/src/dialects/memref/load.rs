#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.load`: load operation
///
/// The `load` op reads an element from a memref at the specified indices.
///
/// The number of indices must match the rank of the memref. The indices must
/// be in-bounds: `0 <= idx < dim_size`.
///
/// Lowerings of `memref.load` may emit no-wrap flags on
/// `llvm.getelementptr` when converting to LLVM. The `inbounds` flag is
/// always emitted (valid since indices are guaranteed in-bounds) and causes
/// undefined behavior if that precondition is violated. The `nuw` flag is
/// emitted only when all strides of the memref are statically non-negative;
/// with negative strides, `nuw` would propagate to intermediate `mul`
/// operations and cause unsigned overflow (poison) even for in-bounds
/// indices.
///
/// The single result of `memref.load` is a value with the same type as the
/// element type of the memref.
///
/// A set `nontemporal` attribute indicates that this load is not expected to
/// be reused in the cache. For details, refer to the
/// [LLVM load instruction](https://llvm.org/docs/LangRef.html#load-instruction).
///
/// A set `invariant` attribute indicates that the referenced memory location
/// contains the same value at all points in the program where it is
/// dereferenceable, so the load may be treated as invariant. For details, refer
/// to the
/// [LLVM load instruction](https://llvm.org/docs/LangRef.html#load-instruction).
///
/// An optional `alignment` attribute allows to specify the byte alignment of the
/// load operation. It must be a positive power of 2. The operation must access
/// memory at an address aligned to this boundary. Violations may lead to
/// architecture-specific faults or performance penalties.
/// A value of 0 indicates no specific alignment requirement.
/// Example:
///
/// ```mlir
/// %0 = memref.load %A[%a, %b] : memref<8x?xi32, #layout, memspace0>
/// ```
#[mlir::op(
    "memref.load",
    format = "$memref `[` $indices `]` attr-dict `:` type($memref)",
    results(result),
    traits(MemRefsNormalizable),
    effects(read(operand = 0)),
    ods(
        "nontemporal" = C::Bool,
        "invariant" = C::Bool
    ),
    types(
        "memref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index,
        "result" = Tp::Not(&Tp::Token)
    ),
    matches("result type matches element type of 'memref'" = With(
        "memref",
        "result",
        Xf::Elem
    ))
)]
pub struct LoadOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false", optional)]
    pub nontemporal: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    #[attr(default = "false", optional)]
    pub invariant: Option<Attribute<'a>>,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(el = memref_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept load_accept_0 {
            input: r#"func.func @zero_d_load(%arg0: memref<f32>) -> f32 {
  %0 = memref.load %arg0[] : memref<f32>
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @zero_d_load(%arg0: memref<f32>) -> f32 {
    %0 = memref.load %arg0[] : memref<f32>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> f32, sym_name = "zero_d_load"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "memref.load"(%arg0) : (memref<f32>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_accept_1 {
            input: r#"func.func @test_basic() {
  %0 = memref.alloc() : memref<i32>
  %1 = memref.load %0[] : memref<i32> loc("alice")
  return
}
"#,
            custom: r#"module {
  func.func @test_basic() {
    %alloc = memref.alloc() : memref<i32>
    %0 = memref.load %alloc[] : memref<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_basic"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    %1 = "memref.load"(%0) : (memref<i32>) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_accept_2 {
            input: r#"func.func @test_bb_args1(%arg0 : memref<i32> loc("foo")) {
  %1 = memref.load %arg0[] : memref<i32> loc("alice")
  return
}
"#,
            custom: r#"module {
  func.func @test_bb_args1(%arg0: memref<i32>) {
    %0 = memref.load %arg0[] : memref<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "test_bb_args1"}> ({
  ^bb0(%arg0: memref<i32>):
    %0 = "memref.load"(%arg0) : (memref<i32>) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_cover_0 {
            input: r#"func.func @load(%memref: memref<1xf32>, %index: index) {
    memref.load %memref[%index] :  memref<1xf32>
    return
}
"#,
            custom: r#"module {
  func.func @load(%arg0: memref<1xf32>, %arg1: index) {
    %0 = memref.load %arg0[%arg1] : memref<1xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xf32>, index) -> (), sym_name = "load"}> ({
  ^bb0(%arg0: memref<1xf32>, %arg1: index):
    %0 = "memref.load"(%arg0, %arg1) : (memref<1xf32>, index) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_cover_1 {
            input: r#"func.func @load_with_alignment(%arg0 : memref<32xf32>, %arg1 : index) {
  %1 = memref.load %arg0[%arg1] {alignment = 32} : memref<32xf32>
  func.return
}
"#,
            custom: r#"module {
  func.func @load_with_alignment(%arg0: memref<32xf32>, %arg1: index) {
    %0 = memref.load %arg0[%arg1] {alignment = 32 : i64} : memref<32xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<32xf32>, index) -> (), sym_name = "load_with_alignment"}> ({
  ^bb0(%arg0: memref<32xf32>, %arg1: index):
    %0 = "memref.load"(%arg0, %arg1) <{alignment = 32 : i64}> : (memref<32xf32>, index) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
