#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.atomic.write`: performs an atomic write
///
/// This operation performs an atomic write.
///
/// The operand `x` is the address to where the `expr` is atomically
/// written w.r.t. multiple threads. The evaluation of `expr` need not be
/// atomic w.r.t. the write to address. In general, the type(x) must
/// dereference to type(expr).
///
/// `hint` is the value of hint (as specified in the hint clause). It is a
/// compile time constant. As the name suggests, this is just a hint for
/// optimization.
///
/// `memory_order` indicates the memory ordering behavior of the construct. It
/// can be one of `seq_cst`, `acq_rel`, `release`, `acquire` or `relaxed`.
///
#[mlir::op(
    "omp.atomic.write",
    ods(
        "hint" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "memory_order" = C::DialectCases(
            "omp.memoryorderkind",
            Pick::OneOf(&[
                "seq_cst",
                "acq_rel",
                "acquire",
                "release",
                "relaxed"
            ])
        )
    ),
    types(
        "x" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "expr" = Tp::Not(&Tp::Token)
    )
)]
pub struct AtomicWriteOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(expr_ty)]
    pub expr: ValueId,
    #[attr(int = "i64", default = "0", optional)]
    pub hint: Option<Attribute<'a>>,
    #[attr(dialect = "omp<memoryorderkind")]
    pub memory_order: Option<Attribute<'a>>,
    pub x_ty: Type<'a>,
    pub expr_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomic_write_accept_0 {
            input: r#"func.func @atomic_write(%a: !llvm.ptr) -> () {
  %1 = arith.constant 1 : i32
  omp.atomic.write %a = %1 hint(none) memory_order(relaxed) : !llvm.ptr, i32
  return
}
"#,
            custom: r#"module {
  func.func @atomic_write(%arg0: !llvm.ptr) {
    %c1_i32 = arith.constant 1 : i32
    omp.atomic.write %arg0 = %c1_i32 memory_order(relaxed) : !llvm.ptr, i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "atomic_write"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    "omp.atomic.write"(%arg0, %0) <{hint = 0 : i64, memory_order = #omp<memoryorderkind relaxed>}> : (!llvm.ptr, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_write_accept_1 {
            input: r#"llvm.func @omp_atomic_write(%x: !llvm.ptr, %expr: i32) -> () {
  omp.atomic.write %x = %expr : !llvm.ptr, i32
  omp.atomic.write %x = %expr memory_order(seq_cst) : !llvm.ptr, i32
  omp.atomic.write %x = %expr memory_order(release) : !llvm.ptr, i32
  omp.atomic.write %x = %expr memory_order(relaxed) : !llvm.ptr, i32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_write(%arg0: !llvm.ptr, %arg1: i32) {
    omp.atomic.write %arg0 = %arg1 : !llvm.ptr, i32
    omp.atomic.write %arg0 = %arg1 memory_order(seq_cst) : !llvm.ptr, i32
    omp.atomic.write %arg0 = %arg1 memory_order(release) : !llvm.ptr, i32
    omp.atomic.write %arg0 = %arg1 memory_order(relaxed) : !llvm.ptr, i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_write", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    "omp.atomic.write"(%arg0, %arg1) : (!llvm.ptr, i32) -> ()
    "omp.atomic.write"(%arg0, %arg1) <{memory_order = #omp<memoryorderkind seq_cst>}> : (!llvm.ptr, i32) -> ()
    "omp.atomic.write"(%arg0, %arg1) <{memory_order = #omp<memoryorderkind release>}> : (!llvm.ptr, i32) -> ()
    "omp.atomic.write"(%arg0, %arg1) <{memory_order = #omp<memoryorderkind relaxed>}> : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_write_accept_2 {
            input: r#"llvm.func @omp_atomic_capture_complex_swap(%x_arg: !llvm.ptr, %v_arg: !llvm.ptr) {
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    %1 = llvm.mlir.undef : !llvm.struct<(f32, f32)>
    %2 = llvm.insertvalue %0, %1[0] : !llvm.struct<(f32, f32)>
    %3 = llvm.insertvalue %0, %2[1] : !llvm.struct<(f32, f32)>
    omp.atomic.capture {
      omp.atomic.read %v_arg = %x_arg : !llvm.ptr, !llvm.ptr, !llvm.struct<(f32, f32)>
      omp.atomic.write %x_arg = %3 : !llvm.ptr, !llvm.struct<(f32, f32)>
    }
    llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_capture_complex_swap(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    %1 = llvm.mlir.undef : !llvm.struct<(f32, f32)>
    %2 = llvm.insertvalue %0, %1[0] : !llvm.struct<(f32, f32)> 
    %3 = llvm.insertvalue %0, %2[1] : !llvm.struct<(f32, f32)> 
    omp.atomic.capture {
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, !llvm.struct<(f32, f32)>
      omp.atomic.write %arg0 = %3 : !llvm.ptr, !llvm.struct<(f32, f32)>
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_capture_complex_swap", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %1 = "llvm.mlir.undef"() : () -> !llvm.struct<(f32, f32)>
    %2 = "llvm.insertvalue"(%1, %0) <{position = array<i64: 0>}> : (!llvm.struct<(f32, f32)>, f32) -> !llvm.struct<(f32, f32)>
    %3 = "llvm.insertvalue"(%2, %0) <{position = array<i64: 1>}> : (!llvm.struct<(f32, f32)>, f32) -> !llvm.struct<(f32, f32)>
    "omp.atomic.capture"() ({
      "omp.atomic.read"(%arg0, %arg1) <{element_type = !llvm.struct<(f32, f32)>}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.atomic.write"(%arg0, %3) : (!llvm.ptr, !llvm.struct<(f32, f32)>) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
