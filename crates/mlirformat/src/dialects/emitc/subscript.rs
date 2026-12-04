#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.subscript`: Subscript operation
///
/// With the `emitc.subscript` operation the subscript operator `[]` can be applied
/// to variables or arguments of array, pointer and opaque type.
///
/// Example:
///
/// ```mlir
/// %i = index.constant 1
/// %j = index.constant 7
/// %0 = emitc.subscript %arg0[%i, %j] : (!emitc.array<4x8xf32>, index, index)
///        -> !emitc.lvalue<f32>
/// %1 = emitc.subscript %arg1[%i] : (!emitc.ptr<i32>, index)
///        -> !emitc.lvalue<i32>
/// ```
#[mlir::op(
    "emitc.subscript",
    verifier,
    format = "$value `[` $indices `]` attr-dict `:` functional-type($value $indices, $result)",
    results(result),
    types(
        "value" = Tp::Or(&[
            Tp::Dialect("emitc.array"),
            Tp::Dialect("emitc.opaque"),
            Tp::Dialect("emitc.ptr")
        ]),
        "result" = Tp::Dialect("emitc.lvalue")
    )
)]
pub struct SubscriptOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub value_ty: Type<'a>,
    pub indices_ty: Vec<Type<'a>>,
    #[dtype(strip = "emitc.lvalue")]
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for SubscriptOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            // `!emitc.array<2x3xT>`: its rank
            if let Some(&a) = ssa.operands(op).first() {
                let text = alloc::string::ToString::to_string(ssa.value_type(a));
                if let Some(body) = text.trim().strip_prefix("!emitc.array<").and_then(|b| b.strip_suffix('>')) {
                    let rank = body.split('x').take_while(|d| d.trim().parse::<u64>().is_ok()).count();
                    let n = ssa.operands(op).len() - 1;
                    if n != rank {
                        return Err(alloc::format!("on array operand requires number of indices ({n}) to match the rank of the array type ({rank})"));
                    }
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subscript_doc {
            input: r#"func.func @f(%arg0: !emitc.array<4x8xf32>, %arg1: !emitc.ptr<i32>) {
  %i = index.constant 1
  %j = index.constant 7
  %0 = emitc.subscript %arg0[%i, %j] : (!emitc.array<4x8xf32>, index, index)
         -> !emitc.lvalue<f32>
  %1 = emitc.subscript %arg1[%i] : (!emitc.ptr<i32>, index)
         -> !emitc.lvalue<i32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !emitc.array<4x8xf32>, %arg1: !emitc.ptr<i32>) {
    %idx1 = index.constant 1
    %idx7 = index.constant 7
    %0 = emitc.subscript %arg0[%idx1, %idx7] : (!emitc.array<4x8xf32>, index, index) -> !emitc.lvalue<f32>
    %1 = emitc.subscript %arg1[%idx1] : (!emitc.ptr<i32>, index) -> !emitc.lvalue<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!emitc.array<4x8xf32>, !emitc.ptr<i32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !emitc.array<4x8xf32>, %arg1: !emitc.ptr<i32>):
    %0 = "index.constant"() <{value = 1 : index}> : () -> index
    %1 = "index.constant"() <{value = 7 : index}> : () -> index
    %2 = "emitc.subscript"(%arg0, %0, %1) : (!emitc.array<4x8xf32>, index, index) -> !emitc.lvalue<f32>
    %3 = "emitc.subscript"(%arg1, %0) : (!emitc.ptr<i32>, index) -> !emitc.lvalue<i32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify subscript_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!emitc.array<4x8xf32>, !emitc.ptr<i32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !emitc.array<4x8xf32>, %arg1: !emitc.ptr<i32>):
    %0 = "index.constant"() <{value = 1 : index}> : () -> index
    %1 = "index.constant"() <{value = 7 : index}> : () -> index
    %2 = "emitc.subscript"(%arg0) : (!emitc.array<4x8xf32>) -> !emitc.lvalue<f32>
    %3 = "emitc.subscript"(%arg1, %0) : (!emitc.ptr<i32>, index) -> !emitc.lvalue<i32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'emitc.subscript' op on array operand requires number of indices (0) to match the rank of the array type (2)"#,
        }
    }
}
