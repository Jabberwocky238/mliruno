#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.atomic_rmw`: atomic read-modify-write operation
///
/// The `memref.atomic_rmw` operation provides a way to perform a read-modify-write
/// sequence that is free from data races. The kind enumeration specifies the
/// modification to perform. The value operand represents the new value to be
/// applied during the modification. The memref operand represents the buffer
/// that the read and write will be performed against, as accessed by the
/// specified indices. The arity of the indices is the rank of the memref. The
/// result represents the latest value that was stored.
///
/// Example:
///
/// ```mlir
/// %x = memref.atomic_rmw "addf" %value, %I[%i] : (f32, memref<10xf32>) -> f32
/// ```
#[mlir::op(
    "memref.atomic_rmw",
    format = "$kind $value `,` $memref `[` $indices `]` attr-dict `:` `(` type($value) `,` type($memref) `)` `->` type($result)",
    results(result),
    effects(
        read(operand = 2),
        write(operand = 2)
    ),
    ods("kind" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            12,
            13,
            14,
            15
        ])
    }),
    types(
        "value" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat
        ]),
        "memref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::AnyFloat
            ]))
        ]),
        "indices" = Tp::Index,
        "result" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat
        ])
    ),
    matches(
        "all of {value, result} have same type" = Same(
            What::Type,
            &[
                "value",
                "result"
            ]
        ),
        "value type matches element type of memref" = With(
            "memref",
            "value",
            Xf::Elem
        )
    )
)]
pub struct AtomicRMWOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(int = "i64")]
    pub kind: AtomicRMWKind,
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
        accept atomic_rmw_accept_0 {
            input: r#"func.func @atomic_rmw_with_offset(%I : memref<10xi32, strided<[1], offset: 5>>, %ival : i32, %i : index) {
  memref.atomic_rmw andi %ival, %I[%i] : (i32, memref<10xi32, strided<[1], offset: 5>>) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @atomic_rmw_with_offset(%arg0: memref<10xi32, strided<[1], offset: 5>>, %arg1: i32, %arg2: index) {
    %0 = memref.atomic_rmw andi %arg1, %arg0[%arg2] : (i32, memref<10xi32, strided<[1], offset: 5>>) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32, strided<[1], offset: 5>>, i32, index) -> (), sym_name = "atomic_rmw_with_offset"}> ({
  ^bb0(%arg0: memref<10xi32, strided<[1], offset: 5>>, %arg1: i32, %arg2: index):
    %0 = "memref.atomic_rmw"(%arg1, %arg0, %arg2) <{kind = 2 : i64}> : (i32, memref<10xi32, strided<[1], offset: 5>>, index) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_rmw_accept_1 {
            input: r#"func.func @atomicrmw_cast_fold(%arg0 : f32, %arg1 : memref<4xf32>, %c : index) {
  %v = memref.cast %arg1 : memref<4xf32> to memref<?xf32>
  %a = memref.atomic_rmw addf %arg0, %v[%c] : (f32, memref<?xf32>) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @atomicrmw_cast_fold(%arg0: f32, %arg1: memref<4xf32>, %arg2: index) {
    %cast = memref.cast %arg1 : memref<4xf32> to memref<?xf32>
    %0 = memref.atomic_rmw addf %arg0, %cast[%arg2] : (f32, memref<?xf32>) -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<4xf32>, index) -> (), sym_name = "atomicrmw_cast_fold"}> ({
  ^bb0(%arg0: f32, %arg1: memref<4xf32>, %arg2: index):
    %0 = "memref.cast"(%arg1) : (memref<4xf32>) -> memref<?xf32>
    %1 = "memref.atomic_rmw"(%arg0, %0, %arg2) <{kind = 0 : i64}> : (f32, memref<?xf32>, index) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_rmw_accept_2 {
            input: r#"func.func @atomic_rmw_no_conversion(%F: memref<10xf32>, %f: f32, %i: index) -> (f32, f32) {
  %x = memref.atomic_rmw addf %f, %F[%i] : (f32, memref<10xf32>) -> f32
  %y = memref.atomic_rmw maximumf %f, %F[%i] : (f32, memref<10xf32>) -> f32
  return %x, %y : f32, f32
}
"#,
            custom: r#"module {
  func.func @atomic_rmw_no_conversion(%arg0: memref<10xf32>, %arg1: f32, %arg2: index) -> (f32, f32) {
    %0 = memref.atomic_rmw addf %arg1, %arg0[%arg2] : (f32, memref<10xf32>) -> f32
    %1 = memref.atomic_rmw maximumf %arg1, %arg0[%arg2] : (f32, memref<10xf32>) -> f32
    return %0, %1 : f32, f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, f32, index) -> (f32, f32), sym_name = "atomic_rmw_no_conversion"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: f32, %arg2: index):
    %0 = "memref.atomic_rmw"(%arg1, %arg0, %arg2) <{kind = 0 : i64}> : (f32, memref<10xf32>, index) -> f32
    %1 = "memref.atomic_rmw"(%arg1, %arg0, %arg2) <{kind = 4 : i64}> : (f32, memref<10xf32>, index) -> f32
    "func.return"(%0, %1) : (f32, f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_rmw_cover_0 {
            input: r#"gpu.module @kernels {
  gpu.func @kernel(%memref: memref<i32>) kernel {
    %c0 = arith.constant 0 : i32
    %c1 = arith.constant 1 : i32
    %c2 = arith.constant 2 : i32
    %block = memref.atomic_rmw addi %c1, %memref[] : (i32, memref<i32>) -> i32
    scf.while: () -> () {
      %value = memref.atomic_rmw addi %c0, %memref[] : (i32, memref<i32>) -> i32
      %cond = arith.cmpi slt, %value, %c2 : i32
      scf.condition(%cond)
    } do {
      scf.yield
    }
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @kernels {
    gpu.func @kernel(%arg0: memref<i32>) kernel {
      %c0_i32 = arith.constant 0 : i32
      %c1_i32 = arith.constant 1 : i32
      %c2_i32 = arith.constant 2 : i32
      %0 = memref.atomic_rmw addi %c1_i32, %arg0[] : (i32, memref<i32>) -> i32
      scf.while : () -> () {
        %1 = memref.atomic_rmw addi %c0_i32, %arg0[] : (i32, memref<i32>) -> i32
        %2 = arith.cmpi slt, %1, %c2_i32 : i32
        scf.condition(%2)
      } do {
        scf.yield
      }
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (memref<i32>) -> (), kernel}> ({
    ^bb0(%arg0: memref<i32>):
      %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %2 = "arith.constant"() <{value = 2 : i32}> : () -> i32
      %3 = "memref.atomic_rmw"(%1, %arg0) <{kind = 1 : i64}> : (i32, memref<i32>) -> i32
      "scf.while"() ({
        %4 = "memref.atomic_rmw"(%0, %arg0) <{kind = 1 : i64}> : (i32, memref<i32>) -> i32
        %5 = "arith.cmpi"(%4, %2) <{predicate = 2 : i64}> : (i32, i32) -> i1
        "scf.condition"(%5) : (i1) -> ()
      }, {
        "scf.yield"() : () -> ()
      }) : () -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
