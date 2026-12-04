#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.match.sync`: Broadcast and compare a value across threads in warp
///
/// The `match.sync` op performs broadcast and compare of operand `val` across
/// all non-exited threads in `thread_mask` and returns a mask depending on the
/// kind and an optional predicate.
///
/// The matching operation kinds are:
/// - `any`: Returns a mask corresponding to the non-exited threads in the
/// `thread_mask` that have the same value of operand `val`.
/// - `all`: Returns a mask and a predicate. If all non-exited threads in the
/// `thread_mask` have the same value of operand `val`, the predicate is set to
/// true and the mask corresponds to the non-exited threads in the
/// `thread_mask`. Otherwise, the predicate is set to false and the mask is 0.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-match-sync)
#[mlir::op(
    "nvvm.match.sync",
    format = "$kind $thread_mask `,` $val attr-dict `:` type($val) `->` type($res)",
    results(res),
    ods("kind" = C::DialectCases(
        "nvvm.match_sync_kind",
        Pick::OneOf(&[
            "any",
            "all"
        ])
    )),
    kinds(operands = [
        K::Integer,
        K::Any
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
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "res" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Dialect("llvm.struct")
        ])
    )
)]
pub struct MatchSyncOp<'a> {
    #[slot(thread_mask_ty)]
    pub thread_mask: ValueId,
    #[slot(val_ty)]
    pub val: ValueId,
    #[attr(dialect = "nvvm<match_sync_kind")]
    pub kind: Attribute<'a>,
    #[dtype(is = i32)]
    pub thread_mask_ty: Type<'a>,
    pub val_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept match_sync_accept_0 {
            input: r#"llvm.func @nvvm_match_sync(%mask: i32, %val32: i32, %val64: i64) {
  %0 = nvvm.match.sync any %mask, %val32 : i32 -> i32
  %1 = nvvm.match.sync all %mask, %val32 : i32 -> !llvm.struct<(i32, i1)>
  %2 = nvvm.match.sync any %mask, %val64 : i64 -> i32
  %3 = nvvm.match.sync all %mask, %val64 : i64 -> !llvm.struct<(i32, i1)>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_match_sync(%arg0: i32, %arg1: i32, %arg2: i64) {
    %0 = nvvm.match.sync any %arg0, %arg1 : i32 -> i32
    %1 = nvvm.match.sync all %arg0, %arg1 : i32 -> !llvm.struct<(i32, i1)>
    %2 = nvvm.match.sync any %arg0, %arg2 : i64 -> i32
    %3 = nvvm.match.sync all %arg0, %arg2 : i64 -> !llvm.struct<(i32, i1)>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_match_sync", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i64):
    %0 = "nvvm.match.sync"(%arg0, %arg1) <{kind = #nvvm<match_sync_kind any>}> : (i32, i32) -> i32
    %1 = "nvvm.match.sync"(%arg0, %arg1) <{kind = #nvvm<match_sync_kind all>}> : (i32, i32) -> !llvm.struct<(i32, i1)>
    %2 = "nvvm.match.sync"(%arg0, %arg2) <{kind = #nvvm<match_sync_kind any>}> : (i32, i64) -> i32
    %3 = "nvvm.match.sync"(%arg0, %arg2) <{kind = #nvvm<match_sync_kind all>}> : (i32, i64) -> !llvm.struct<(i32, i1)>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
