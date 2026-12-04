#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.distinct_objects`: assumption that acesses to specific memrefs will never alias
///
/// The `distinct_objects` operation takes a list of memrefs and returns the same
/// memrefs, with the additional assumption that accesses to them will never
/// alias with each other. This means that loads and stores to different
/// memrefs in the list can be safely reordered.
///
/// If the memrefs do alias, the load/store behavior is undefined. This
/// operation doesn't affect the semantics of a valid program. It is
/// intended for optimization purposes, allowing the compiler to generate more
/// efficient code based on the non-aliasing assumption. The optimization is
/// best-effort.
///
/// Example:
///
/// ```mlir
/// %1, %2 = memref.distinct_objects %a, %b : memref<?xf32>, memref<?xf32>
/// ```
#[mlir::op(
    "memref.distinct_objects",
    format = "$operands attr-dict `:` type($operands)",
    results(results),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        DistinctObjectsTrait
    ),
    effects(),
    types(
        "operands" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "results" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    verifier
)]
pub struct DistinctObjectsOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
    #[dtype(eq = operands_ty)]
    pub results: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for DistinctObjectsOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            if __inputs != __outputs {
                return Err("operand types and result types must match".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept distinct_objects_accept_0 {
            input: r#"func.func @distinct_objects_noop(%arg0: memref<?xf16>) -> memref<?xf16> {
  %1 = memref.distinct_objects %arg0 : memref<?xf16>
  return %1 : memref<?xf16>
}
"#,
            custom: r#"module {
  func.func @distinct_objects_noop(%arg0: memref<?xf16>) -> memref<?xf16> {
    %0 = memref.distinct_objects %arg0 : memref<?xf16>
    return %0 : memref<?xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf16>) -> memref<?xf16>, sym_name = "distinct_objects_noop"}> ({
  ^bb0(%arg0: memref<?xf16>):
    %0 = "memref.distinct_objects"(%arg0) : (memref<?xf16>) -> memref<?xf16>
    "func.return"(%0) : (memref<?xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept distinct_objects_accept_1 {
            input: r#"func.func @distinct_objects(%arg: memref<?xf32>, %arg1: memref<?xf32>) attributes {test.ptr = "func"} {
  %0, %1 = memref.distinct_objects %arg, %arg1 {test.ptr = "distinct"} : memref<?xf32>, memref<?xf32>
  return
}
"#,
            custom: r#"module {
  func.func @distinct_objects(%arg0: memref<?xf32>, %arg1: memref<?xf32>) attributes {test.ptr = "func"} {
    %0:2 = memref.distinct_objects %arg0, %arg1 {test.ptr = "distinct"} : memref<?xf32>, memref<?xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, memref<?xf32>) -> (), sym_name = "distinct_objects"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: memref<?xf32>):
    %0:2 = "memref.distinct_objects"(%arg0, %arg1) {test.ptr = "distinct"} : (memref<?xf32>, memref<?xf32>) -> (memref<?xf32>, memref<?xf32>)
    "func.return"() : () -> ()
  }) {test.ptr = "func"} : () -> ()
}) : () -> ()

"#,
        }
        accept distinct_objects_accept_2 {
            input: r#"func.func @distinct_objects(%arg0: memref<?xf16>, %arg1: memref<?xf32>, %arg2: memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>) {
  %1, %2, %3 = memref.distinct_objects %arg0, %arg1, %arg2 : memref<?xf16>, memref<?xf32>, memref<?xf64>
  return %1, %2, %3 : memref<?xf16>, memref<?xf32>, memref<?xf64>
}
"#,
            custom: r#"module {
  func.func @distinct_objects(%arg0: memref<?xf16>, %arg1: memref<?xf32>, %arg2: memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>) {
    %0:3 = memref.distinct_objects %arg0, %arg1, %arg2 : memref<?xf16>, memref<?xf32>, memref<?xf64>
    return %0#0, %0#1, %0#2 : memref<?xf16>, memref<?xf32>, memref<?xf64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>), sym_name = "distinct_objects"}> ({
  ^bb0(%arg0: memref<?xf16>, %arg1: memref<?xf32>, %arg2: memref<?xf64>):
    %0:3 = "memref.distinct_objects"(%arg0, %arg1, %arg2) : (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> (memref<?xf16>, memref<?xf32>, memref<?xf64>)
    "func.return"(%0#0, %0#1, %0#2) : (memref<?xf16>, memref<?xf32>, memref<?xf64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify distinct_objects_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf16>) -> memref<?xf16>, sym_name = "distinct_objects_noop"}> ({
  ^bb0(%arg0: memref<?xf16>):
    %0 = "memref.distinct_objects"() : () -> memref<?xf16>
    "func.return"(%0) : (memref<?xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'memref.distinct_objects' op operand types and result types must match"#,
        }
    }
}
