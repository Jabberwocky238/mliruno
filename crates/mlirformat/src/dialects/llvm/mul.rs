#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.mul",
    format = "$lhs `,` $rhs ($overflowFlags^)? attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative,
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
pub struct MulOp<'a> {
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
        accept mul_accept_0 {
            input: r#"llvm.func @dialect_attr_translation_multi(%a: i64, %b: i64, %c: i64) -> i64 {
  %ab = llvm.add %a, %b {test.add_annotation = "add"} : i64
  %r = llvm.mul %ab, %c {test.add_annotation = "mul"} : i64
  llvm.return {test.add_annotation = "ret"} %r : i64
}
"#,
            custom: r#"module {
  llvm.func @dialect_attr_translation_multi(%arg0: i64, %arg1: i64, %arg2: i64) -> i64 {
    %0 = llvm.add %arg0, %arg1 {test.add_annotation = "add"} : i64
    %1 = llvm.mul %0, %arg2 {test.add_annotation = "mul"} : i64
    llvm.return {test.add_annotation = "ret"} %1 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 (i64, i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "dialect_attr_translation_multi", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i64, %arg1: i64, %arg2: i64):
    %0 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> {test.add_annotation = "add"} : (i64, i64) -> i64
    %1 = "llvm.mul"(%0, %arg2) <{overflowFlags = 0 : i32}> {test.add_annotation = "mul"} : (i64, i64) -> i64
    "llvm.return"(%1) {test.add_annotation = "ret"} : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mul_accept_1 {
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
        accept mul_accept_2 {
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
    }
}
