#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.invariant.end",
    format = "$start `,` $size `,` $ptr attr-dict `:` qualified(type($ptr))",
    ods("size" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    types(
        "start" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(0)
        ]),
        "ptr" = Tp::Dialect("llvm.ptr")
    )
)]
pub struct InvariantEndOp<'a> {
    #[slot(start_ty)]
    pub start: ValueId,
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(int = "i64")]
    pub size: Attribute<'a>,
    #[dtype(is = "!llvm.ptr")]
    pub start_ty: Type<'a>,
    pub ptr_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_invariant_end_accept_0 {
            input: r#"llvm.func @direct_promotable_use_is_fine_on_accessor() -> i32 {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.alloca %0 x !llvm.struct<"foo", (i32, f64, i32)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
  %2 = llvm.getelementptr %1[0, 2] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<"foo", (i32, f64, i32)>
  %3 = llvm.intr.invariant.start 2, %2 : !llvm.ptr
  %4 = llvm.load %2 : !llvm.ptr -> i32
  llvm.intr.invariant.end %3, 2, %2 : !llvm.ptr
  llvm.return %4 : i32
}
"#,
            custom: r#"module {
  llvm.func @direct_promotable_use_is_fine_on_accessor() -> i32 {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<"foo", (i32, f64, i32)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %2 = llvm.getelementptr %1[0, 2] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<"foo", (i32, f64, i32)>
    %3 = llvm.intr.invariant.start 2, %2 : !llvm.ptr
    %4 = llvm.load %2 : !llvm.ptr -> i32
    llvm.intr.invariant.end %3, 2, %2 : !llvm.ptr
    llvm.return %4 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "direct_promotable_use_is_fine_on_accessor", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.alloca"(%0) <{alignment = 8 : i64, elem_type = !llvm.struct<"foo", (i32, f64, i32)>}> : (i32) -> !llvm.ptr
    %2 = "llvm.getelementptr"(%1) <{elem_type = !llvm.struct<"foo", (i32, f64, i32)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 2>}> : (!llvm.ptr) -> !llvm.ptr
    %3 = "llvm.intr.invariant.start"(%2) <{size = 2 : i64}> : (!llvm.ptr) -> !llvm.ptr
    %4 = "llvm.load"(%2) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.intr.invariant.end"(%3, %2) <{size = 2 : i64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"(%4) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intr_invariant_end_accept_1 {
            input: r#"llvm.func @discardable_use_tree() {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.constant(2 : i64) : i64
  %2 = llvm.alloca %0 x i8 {alignment = 8 : i64} : (i32) -> !llvm.ptr
  %3 = llvm.bitcast %2 : !llvm.ptr to !llvm.ptr
  %4 = llvm.bitcast %3 : !llvm.ptr to !llvm.ptr
  llvm.intr.lifetime.start %3 : !llvm.ptr
  llvm.intr.lifetime.start %4 : !llvm.ptr
  %5 = llvm.intr.invariant.start 2, %3 : !llvm.ptr
  llvm.intr.invariant.end %5, 2, %3 : !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @discardable_use_tree() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.constant(2 : i64) : i64
    %2 = llvm.alloca %0 x i8 {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %3 = llvm.bitcast %2 : !llvm.ptr to !llvm.ptr
    %4 = llvm.bitcast %3 : !llvm.ptr to !llvm.ptr
    llvm.intr.lifetime.start %3 : !llvm.ptr
    llvm.intr.lifetime.start %4 : !llvm.ptr
    %5 = llvm.intr.invariant.start 2, %3 : !llvm.ptr
    llvm.intr.invariant.end %5, 2, %3 : !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "discardable_use_tree", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 2 : i64}> : () -> i64
    %2 = "llvm.alloca"(%0) <{alignment = 8 : i64, elem_type = i8}> : (i32) -> !llvm.ptr
    %3 = "llvm.bitcast"(%2) : (!llvm.ptr) -> !llvm.ptr
    %4 = "llvm.bitcast"(%3) : (!llvm.ptr) -> !llvm.ptr
    "llvm.intr.lifetime.start"(%3) : (!llvm.ptr) -> ()
    "llvm.intr.lifetime.start"(%4) : (!llvm.ptr) -> ()
    %5 = "llvm.intr.invariant.start"(%3) <{size = 2 : i64}> : (!llvm.ptr) -> !llvm.ptr
    "llvm.intr.invariant.end"(%5, %3) <{size = 2 : i64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
