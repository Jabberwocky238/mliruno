#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.vote.sync`: Vote across thread group
///
/// The `vote.sync` op will cause executing thread to wait until all non-exited
/// threads corresponding to membermask have executed `vote.sync` with the same
/// qualifiers and same membermask value before resuming execution.
///
/// The vote operation kinds are:
/// - `any`: True if source predicate is True for some thread in membermask.
/// - `all`: True if source predicate is True for all non-exited threads in
///   membermask.
/// - `uni`: True if source predicate has the same value in all non-exited
///   threads in membermask.
/// - `ballot`: In the ballot form, the destination result is a 32 bit integer.
///   In this form, the predicate from each thread in membermask are copied into
///   the corresponding bit position of the result, where the bit position
///   corresponds to the thread's lane id.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-vote-sync)
#[mlir::op(
    "nvvm.vote.sync",
    format = "$kind $mask `,` $pred attr-dict `->` type($res)",
    results(res),
    ods("kind" = C::DialectCases(
        "nvvm.vote_sync_kind",
        Pick::OneOf(&[
            "any",
            "all",
            "ballot",
            "uni"
        ])
    )),
    kinds(operands = [
        K::Integer,
        K::Integer
    ]),
    types(
        "mask" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "pred" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "res" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            )
        ])
    )
)]
pub struct VoteSyncOp<'a> {
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(pred_ty)]
    pub pred: ValueId,
    #[attr(dialect = "nvvm<vote_sync_kind")]
    pub kind: Attribute<'a>,
    #[dtype(is = i32)]
    pub mask_ty: Type<'a>,
    #[dtype(is = i1)]
    pub pred_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept vote_sync_upstream {
            input: r#"llvm.func @nvvm_vote(%0 : i32, %1 : i1) -> i32 {
  %3 = nvvm.vote.sync ballot %0, %1 -> i32
  %4 = nvvm.vote.sync all %0, %1 -> i1
  %5 = nvvm.vote.sync any %0, %1 -> i1
  %6 = nvvm.vote.sync uni %0, %1 -> i1
  llvm.return %3 : i32
}
"#,
            custom: r#"module {
  llvm.func @nvvm_vote(%arg0: i32, %arg1: i1) -> i32 {
    %0 = nvvm.vote.sync ballot %arg0, %arg1 -> i32
    %1 = nvvm.vote.sync all %arg0, %arg1 -> i1
    %2 = nvvm.vote.sync any %arg0, %arg1 -> i1
    %3 = nvvm.vote.sync uni %arg0, %arg1 -> i1
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_vote", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i1):
    %0 = "nvvm.vote.sync"(%arg0, %arg1) <{kind = #nvvm<vote_sync_kind ballot>}> : (i32, i1) -> i32
    %1 = "nvvm.vote.sync"(%arg0, %arg1) <{kind = #nvvm<vote_sync_kind all>}> : (i32, i1) -> i1
    %2 = "nvvm.vote.sync"(%arg0, %arg1) <{kind = #nvvm<vote_sync_kind any>}> : (i32, i1) -> i1
    %3 = "nvvm.vote.sync"(%arg0, %arg1) <{kind = #nvvm<vote_sync_kind uni>}> : (i32, i1) -> i1
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
