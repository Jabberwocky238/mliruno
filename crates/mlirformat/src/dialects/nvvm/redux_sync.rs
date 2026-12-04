#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Nvvm as Rules;
use crate::FloatKind;
use crate::Type;

/// `nvvm.redux.sync`: Redux Sync Op
///
/// `redux.sync` performs a reduction operation `kind` of the 32 bit source
/// register across all non-exited threads in the membermask.
///
/// The `abs` and `nan` attributes can be used in the case of f32 input type,
/// where the `abs` attribute causes the absolute value of the input to be used
/// in the reduction operation, and the `nan` attribute causes the reduction
/// operation to return NaN if any of the inputs to participating threads are
/// NaN.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-redux-sync)
#[mlir::op(
    "nvvm.redux.sync",
    format = "$kind $val `,` $mask_and_clamp attr-dict `:` type($val) `->` type($res)",
    results(res),
    traits(NVVMRequiresSM = [800]),
    ods(
        "kind" = C::DialectCases(
            "nvvm.reduction_kind",
            Pick::OneOf(&[
                "add",
                "and",
                "max",
                "min",
                "or",
                "umax",
                "umin",
                "xor",
                "fmin",
                "fmax"
            ])
        ),
        "abs" = C::Bool,
        "nan" = C::Bool
    ),
    kinds(operands = [
        K::Any,
        K::Integer
    ]),
    types(
        "val" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32)
        ]),
        "mask_and_clamp" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32)
        ])
    ),
    matches("all of {res, val} have same type" = Same(
        What::Type,
        &[
            "res",
            "val"
        ]
    )),
    verifier
)]
pub struct ReduxOp<'a> {
    #[slot(res)]
    pub val: ValueId,
    #[slot(mask_and_clamp_ty)]
    pub mask_and_clamp: ValueId,
    #[attr(dialect = "nvvm<reduction_kind")]
    pub kind: Attribute<'a>,
    #[attr(default = "false")]
    pub abs: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub nan: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub mask_and_clamp_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for ReduxOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let is = |k: FloatKind| matches!(Rules::base(op), Some(Type::Float(f)) if *f == k);
            if !is(FloatKind::F32) && __outputs.len() == 1 {
                if Rules::flag(op, "abs") {
                    return Err("abs attribute is supported only for f32 type".into());
                }
                if Rules::flag(op, "nan") {
                    return Err("nan attribute is supported only for f32 type".into());
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept redux_sync_accept_0 {
            input: r#"llvm.func @nvvm_redux_sync(%value: i32, %offset: i32) {
  %0 = nvvm.redux.sync add %value, %offset: i32 -> i32
  %1 = nvvm.redux.sync umax %value, %offset: i32 -> i32
  %2 = nvvm.redux.sync umin %value, %offset: i32 -> i32
  %3 = nvvm.redux.sync and %value, %offset: i32 -> i32
  %4 = nvvm.redux.sync or %value, %offset: i32 -> i32
  %5 = nvvm.redux.sync xor %value, %offset: i32 -> i32
  %6 = nvvm.redux.sync max %value, %offset: i32 -> i32
  %7 = nvvm.redux.sync min %value, %offset: i32 -> i32
  llvm.return
}

llvm.func @nvvm_redux_sync_f32(%value: f32, %offset: i32) {
  %0 = nvvm.redux.sync fmin %value, %offset: f32 -> f32
  %1 = nvvm.redux.sync fmin %value, %offset {abs = true}: f32 -> f32
  %2 = nvvm.redux.sync fmin %value, %offset {nan = true}: f32 -> f32
  %3 = nvvm.redux.sync fmin %value, %offset {abs = true, nan = true}: f32 -> f32
  %4 = nvvm.redux.sync fmax %value, %offset: f32 -> f32
  %5 = nvvm.redux.sync fmax %value, %offset {abs = true}: f32 -> f32
  %6 = nvvm.redux.sync fmax %value, %offset {nan = true}: f32 -> f32
  %7 = nvvm.redux.sync fmax %value, %offset {abs = true, nan = true}: f32 -> f32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_redux_sync(%arg0: i32, %arg1: i32) {
    %0 = nvvm.redux.sync add %arg0, %arg1 : i32 -> i32
    %1 = nvvm.redux.sync umax %arg0, %arg1 : i32 -> i32
    %2 = nvvm.redux.sync umin %arg0, %arg1 : i32 -> i32
    %3 = nvvm.redux.sync and %arg0, %arg1 : i32 -> i32
    %4 = nvvm.redux.sync or %arg0, %arg1 : i32 -> i32
    %5 = nvvm.redux.sync xor %arg0, %arg1 : i32 -> i32
    %6 = nvvm.redux.sync max %arg0, %arg1 : i32 -> i32
    %7 = nvvm.redux.sync min %arg0, %arg1 : i32 -> i32
    llvm.return
  }
  llvm.func @nvvm_redux_sync_f32(%arg0: f32, %arg1: i32) {
    %0 = nvvm.redux.sync fmin %arg0, %arg1 : f32 -> f32
    %1 = nvvm.redux.sync fmin %arg0, %arg1 {abs = true} : f32 -> f32
    %2 = nvvm.redux.sync fmin %arg0, %arg1 {nan = true} : f32 -> f32
    %3 = nvvm.redux.sync fmin %arg0, %arg1 {abs = true, nan = true} : f32 -> f32
    %4 = nvvm.redux.sync fmax %arg0, %arg1 : f32 -> f32
    %5 = nvvm.redux.sync fmax %arg0, %arg1 {abs = true} : f32 -> f32
    %6 = nvvm.redux.sync fmax %arg0, %arg1 {nan = true} : f32 -> f32
    %7 = nvvm.redux.sync fmax %arg0, %arg1 {abs = true, nan = true} : f32 -> f32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_redux_sync", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: i32, %arg3: i32):
    %8 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind add>, nan = false}> : (i32, i32) -> i32
    %9 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind umax>, nan = false}> : (i32, i32) -> i32
    %10 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind umin>, nan = false}> : (i32, i32) -> i32
    %11 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind and>, nan = false}> : (i32, i32) -> i32
    %12 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind or>, nan = false}> : (i32, i32) -> i32
    %13 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind xor>, nan = false}> : (i32, i32) -> i32
    %14 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind max>, nan = false}> : (i32, i32) -> i32
    %15 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind min>, nan = false}> : (i32, i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_redux_sync_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: i32):
    %0 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = false, kind = #nvvm<reduction_kind fmin>, nan = false}> : (f32, i32) -> f32
    %1 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = true, kind = #nvvm<reduction_kind fmin>, nan = false}> : (f32, i32) -> f32
    %2 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = false, kind = #nvvm<reduction_kind fmin>, nan = true}> : (f32, i32) -> f32
    %3 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = true, kind = #nvvm<reduction_kind fmin>, nan = true}> : (f32, i32) -> f32
    %4 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = false, kind = #nvvm<reduction_kind fmax>, nan = false}> : (f32, i32) -> f32
    %5 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = true, kind = #nvvm<reduction_kind fmax>, nan = false}> : (f32, i32) -> f32
    %6 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = false, kind = #nvvm<reduction_kind fmax>, nan = true}> : (f32, i32) -> f32
    %7 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = true, kind = #nvvm<reduction_kind fmax>, nan = true}> : (f32, i32) -> f32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify redux_sync_reject_verify_1 {
            input: r#"llvm.func @redux_sync_non_matching_types(%value: i32, %offset: i32) {
  %res = nvvm.redux.sync add %value, %offset: i32 -> f32
  llvm.return
}
"#,
            error: r#"'nvvm.redux.sync' op failed to verify that all of {res, val} have same type"#,
        }
        reject_verify redux_sync_reject_verify_2 {
            input: r#"llvm.func @redux_sync_i32_with_abs(%value: i32, %offset: i32) {
  %res = nvvm.redux.sync add %value, %offset {abs = true}: i32 -> i32
  llvm.return
}
"#,
            error: r#"'nvvm.redux.sync' op abs attribute is supported only for f32 type"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for ReduxOp<'a> {}
