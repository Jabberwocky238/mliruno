#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.sub",
    format = "$lhs `,` $rhs ($overflowFlags^)? attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    types(
        "lhs" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ]),
        "rhs" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ]),
        "res" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ])
    )
)]
pub struct SubOp<'a> {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(name = "overflowFlags", int = "i32", default = "0", bits = "overflow/, /none=0;nsw=1;nuw=2")]
    pub overflow_flags: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sub_accept_0 {
            input: r#"llvm.func @single(%x: i32, %y: i32, %zaddr: !llvm.ptr) {
  %a = llvm.sub %x, %y : i32
  llvm.store %a, %zaddr : i32, !llvm.ptr
  omp.single {
    %z = llvm.add %x, %y : i32
    llvm.store %z, %zaddr : i32, !llvm.ptr
    omp.terminator
  }
  %b = llvm.mul %x, %y : i32
  llvm.store %b, %zaddr : i32, !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @single(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr) {
    %0 = llvm.sub %arg0, %arg1 : i32
    llvm.store %0, %arg2 : i32, !llvm.ptr
    omp.single {
      %2 = llvm.add %arg0, %arg1 : i32
      llvm.store %2, %arg2 : i32, !llvm.ptr
      omp.terminator
    }
    %1 = llvm.mul %arg0, %arg1 : i32
    llvm.store %1, %arg2 : i32, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "single", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.sub"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%0, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.single"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      %2 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%2, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    %1 = "llvm.mul"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%1, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sub_accept_1 {
            input: r#"llvm.func @intflags_func(%arg0: i64, %arg1: i64) {
  %0 = llvm.add %arg0, %arg1 overflow <nsw> : i64
  %1 = llvm.sub %arg0, %arg1 overflow <nuw> : i64
  %2 = llvm.mul %arg0, %arg1 overflow <nsw, nuw> : i64
  %3 = llvm.shl %arg0, %arg1 overflow <nsw, nuw> : i64
  %4 = llvm.trunc %arg1 overflow<nuw> : i64 to i32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @intflags_func(%arg0: i64, %arg1: i64) {
    %0 = llvm.add %arg0, %arg1 overflow<nsw> : i64
    %1 = llvm.sub %arg0, %arg1 overflow<nuw> : i64
    %2 = llvm.mul %arg0, %arg1 overflow<nsw, nuw> : i64
    %3 = llvm.shl %arg0, %arg1 overflow<nsw, nuw> : i64
    %4 = llvm.trunc %arg1 overflow<nuw> : i64 to i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "intflags_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i64, %arg1: i64):
    %0 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 1 : i32}> : (i64, i64) -> i64
    %1 = "llvm.sub"(%arg0, %arg1) <{overflowFlags = 2 : i32}> : (i64, i64) -> i64
    %2 = "llvm.mul"(%arg0, %arg1) <{overflowFlags = 3 : i32}> : (i64, i64) -> i64
    %3 = "llvm.shl"(%arg0, %arg1) <{overflowFlags = 3 : i32}> : (i64, i64) -> i64
    %4 = "llvm.trunc"(%arg1) <{overflowFlags = 2 : i32}> : (i64) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sub_accept_2 {
            input: r#"llvm.func @single_nowait(%x: i32, %y: i32, %zaddr: !llvm.ptr) {
  %a = llvm.sub %x, %y : i32
  llvm.store %a, %zaddr : i32, !llvm.ptr
  omp.single nowait {
    %z = llvm.add %x, %y : i32
    llvm.store %z, %zaddr : i32, !llvm.ptr
    omp.terminator
  }
  %t = llvm.mul %x, %y : i32
  llvm.store %t, %zaddr : i32, !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @single_nowait(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr) {
    %0 = llvm.sub %arg0, %arg1 : i32
    llvm.store %0, %arg2 : i32, !llvm.ptr
    omp.single nowait {
      %2 = llvm.add %arg0, %arg1 : i32
      llvm.store %2, %arg2 : i32, !llvm.ptr
      omp.terminator
    }
    %1 = llvm.mul %arg0, %arg1 : i32
    llvm.store %1, %arg2 : i32, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "single_nowait", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.sub"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%0, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.single"() <{nowait, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      %2 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%2, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    %1 = "llvm.mul"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%1, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
