#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.shfl.sync`: NVVM Dialect Op for shfl.sync
///
/// The `shfl.sync` Op implements data shuffle within threads of a warp.
/// The `thread_mask` denotes the threads participating in the Op where
/// the bit position corresponds to a particular thread's laneid.
/// The `offset` specifies a source lane or source lane offset
/// (depending on `kind`). The `val` is the input value to be copied from
/// the source. The `mask_and_clamp` contains two packed values specifying
/// a mask for logically splitting warps into sub-segments and an upper bound
/// for clamping the source lane index.
///
/// The `return_value_and_is_valid` unit attribute can be specified to indicate
/// that the return value is a two-element struct, where the first element is
/// the result value and the second element is a predicate indicating if the
/// computed source lane index is valid.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#data-movement-and-conversion-instructions-shfl-sync)
#[mlir::op(
    "nvvm.shfl.sync",
    format = "$kind $thread_mask `,` $val `,` $offset `,` $mask_and_clamp attr-dict `:` type($val) `->` type($res)",
    results(res),
    traits(NVVMRequiresSM = [300]),
    ods(
        "kind" = C::DialectCases(
            "nvvm.shfl_kind",
            Pick::OneOf(&[
                "bfly",
                "up",
                "down",
                "idx"
            ])
        ),
        "return_value_and_is_valid" = C::Unit
    ),
    kinds(operands = [
        K::Integer,
        K::Any,
        K::Integer,
        K::Integer
    ]),
    types(
        "thread_mask" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "val" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32)
        ]),
        "offset" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "mask_and_clamp" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32),
            Tp::Dialect("llvm.struct")
        ])
    )
)]
pub struct ShflOp<'a> {
    #[slot(thread_mask_ty)]
    pub thread_mask: ValueId,
    #[slot(val_ty)]
    pub val: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(mask_and_clamp_ty)]
    pub mask_and_clamp: ValueId,
    #[attr(dialect = "nvvm<shfl_kind")]
    pub kind: Attribute<'a>,
    pub return_value_and_is_valid: bool,
    #[dtype(is = i32)]
    pub thread_mask_ty: Type<'a>,
    pub val_ty: Type<'a>,
    #[dtype(is = i32)]
    pub offset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub mask_and_clamp_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify shfl_sync_reject_verify_0 {
            input: r#"func.func @nvvm_invalid_shfl_invalid_return_type_1(%arg0 : i32, %arg1 : f32, %arg2 : i32, %arg3 : i32) {
  %0 = nvvm.shfl.sync bfly %arg0, %arg1, %arg2, %arg3 : f32 -> i32
}
"#,
            error: r#"'nvvm.shfl.sync' op expected return type to be of type 'f32' but got 'i32' instead"#,
        }
        reject_verify shfl_sync_reject_verify_1 {
            input: r#"func.func @nvvm_invalid_shfl_pred(%arg0 : i32, %arg1 : f32, %arg2 : i32, %arg3 : i32) {
  %0 = nvvm.shfl.sync bfly %arg0, %arg1, %arg2, %arg3 : f32 -> !llvm.struct<(f32, i1)>
}
"#,
            error: r#"'nvvm.shfl.sync' op "return_value_and_is_valid" attribute must be specified when the return type is a struct type"#,
        }
        accept shfl_sync_cover_0 {
            input: r#"func.func @nvvm_shfl_pred(
    %arg0 : i32, %arg1 : i32, %arg2 : i32,
    %arg3 : i32, %arg4 : f32) -> !llvm.struct<(i32, i1)> {
  %0 = nvvm.shfl.sync bfly %arg0, %arg3, %arg1, %arg2 {return_value_and_is_valid} : i32 -> !llvm.struct<(i32, i1)>
  %1 = nvvm.shfl.sync bfly %arg0, %arg4, %arg1, %arg2 {return_value_and_is_valid} : f32 -> !llvm.struct<(f32, i1)>
  llvm.return %0 : !llvm.struct<(i32, i1)>
}
"#,
            custom: r#"module {
  func.func @nvvm_shfl_pred(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: f32) -> !llvm.struct<(i32, i1)> {
    %0 = nvvm.shfl.sync bfly %arg0, %arg3, %arg1, %arg2 {return_value_and_is_valid} : i32 -> !llvm.struct<(i32, i1)>
    %1 = nvvm.shfl.sync bfly %arg0, %arg4, %arg1, %arg2 {return_value_and_is_valid} : f32 -> !llvm.struct<(f32, i1)>
    llvm.return %0 : !llvm.struct<(i32, i1)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32, i32, i32, f32) -> !llvm.struct<(i32, i1)>, sym_name = "nvvm_shfl_pred"}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: f32):
    %0 = "nvvm.shfl.sync"(%arg0, %arg3, %arg1, %arg2) <{kind = #nvvm<shfl_kind bfly>, return_value_and_is_valid}> : (i32, i32, i32, i32) -> !llvm.struct<(i32, i1)>
    %1 = "nvvm.shfl.sync"(%arg0, %arg4, %arg1, %arg2) <{kind = #nvvm<shfl_kind bfly>, return_value_and_is_valid}> : (i32, f32, i32, i32) -> !llvm.struct<(f32, i1)>
    "llvm.return"(%0) : (!llvm.struct<(i32, i1)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shfl_sync_cover_1 {
            input: r#"func.func @nvvm_shfl(
    %arg0 : i32, %arg1 : i32, %arg2 : i32,
    %arg3 : i32, %arg4 : f32) -> i32 {
  %0 = nvvm.shfl.sync bfly %arg0, %arg3, %arg1, %arg2 : i32 -> i32
  %1 = nvvm.shfl.sync bfly %arg0, %arg4, %arg1, %arg2 : f32 -> f32
  %2 = nvvm.shfl.sync up %arg0, %arg4, %arg1, %arg2 : f32 -> f32
  %3 = nvvm.shfl.sync down %arg0, %arg4, %arg1, %arg2 : f32 -> f32
  %4 = nvvm.shfl.sync idx %arg0, %arg4, %arg1, %arg2 : f32 -> f32
  llvm.return %0 : i32
}
"#,
            custom: r#"module {
  func.func @nvvm_shfl(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: f32) -> i32 {
    %0 = nvvm.shfl.sync bfly %arg0, %arg3, %arg1, %arg2 : i32 -> i32
    %1 = nvvm.shfl.sync bfly %arg0, %arg4, %arg1, %arg2 : f32 -> f32
    %2 = nvvm.shfl.sync up %arg0, %arg4, %arg1, %arg2 : f32 -> f32
    %3 = nvvm.shfl.sync down %arg0, %arg4, %arg1, %arg2 : f32 -> f32
    %4 = nvvm.shfl.sync idx %arg0, %arg4, %arg1, %arg2 : f32 -> f32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32, i32, i32, f32) -> i32, sym_name = "nvvm_shfl"}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: f32):
    %0 = "nvvm.shfl.sync"(%arg0, %arg3, %arg1, %arg2) <{kind = #nvvm<shfl_kind bfly>}> : (i32, i32, i32, i32) -> i32
    %1 = "nvvm.shfl.sync"(%arg0, %arg4, %arg1, %arg2) <{kind = #nvvm<shfl_kind bfly>}> : (i32, f32, i32, i32) -> f32
    %2 = "nvvm.shfl.sync"(%arg0, %arg4, %arg1, %arg2) <{kind = #nvvm<shfl_kind up>}> : (i32, f32, i32, i32) -> f32
    %3 = "nvvm.shfl.sync"(%arg0, %arg4, %arg1, %arg2) <{kind = #nvvm<shfl_kind down>}> : (i32, f32, i32, i32) -> f32
    %4 = "nvvm.shfl.sync"(%arg0, %arg4, %arg1, %arg2) <{kind = #nvvm<shfl_kind idx>}> : (i32, f32, i32, i32) -> f32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
