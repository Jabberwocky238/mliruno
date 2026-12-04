#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.allocate_free`: free-op paired with allocate directive
///
/// At the end of the scope each list item allocated using allocate directive
/// should be deallocated(using this free operation).
///
/// `allocator` specifies the memory allocator to be used for allocations
/// associated with the construct on which the clause appears.
#[mlir::op(
    "omp.allocate_free",
    format = "`(` $varList `:` type($varList) `)` oilist(`allocator` `(` $allocator `:` type($allocator) `)`) attr-dict",
    traits(AttrSizedOperandSegments),
    types(
        "varList" = Tp::Not(&Tp::Token),
        "allocator" = Tp::Int(
            None,
            None
        )
    )
)]
pub struct AllocateFreeOp<'a> {
    #[slot(var_list_ty, name = "varList")]
    pub var_list: Vec<ValueId>,
    #[slot(allocator_ty)]
    pub allocator: Vec<ValueId>,
    pub var_list_ty: Vec<Type<'a>>,
    pub allocator_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept allocate_free_accept_0 {
            input: r#"llvm.func @test_allocate_default(%arg0: !llvm.ptr) {
  omp.allocate_dir (%arg0 : !llvm.ptr)
  omp.allocate_free (%arg0 : !llvm.ptr)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test_allocate_default(%arg0: !llvm.ptr) {
    omp.allocate_dir(%arg0 : !llvm.ptr)
    omp.allocate_free(%arg0 : !llvm.ptr)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "test_allocate_default", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.allocate_dir"(%arg0) <{operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "omp.allocate_free"(%arg0) <{operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept allocate_free_accept_1 {
            input: r#"llvm.func @test_allocate_align_only(%arg0: !llvm.ptr) {
  omp.allocate_dir (%arg0 : !llvm.ptr) align(16)
  omp.allocate_free (%arg0 : !llvm.ptr)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test_allocate_align_only(%arg0: !llvm.ptr) {
    omp.allocate_dir(%arg0 : !llvm.ptr) align(16)
    omp.allocate_free(%arg0 : !llvm.ptr)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "test_allocate_align_only", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.allocate_dir"(%arg0) <{align = 16 : i64, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "omp.allocate_free"(%arg0) <{operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept allocate_free_accept_2 {
            input: r#"llvm.func @test_allocate_allocator_only(%arg0: !llvm.ptr) {
  %alloc1 = llvm.mlir.constant(1 : i32) : i32
  omp.allocate_dir (%arg0 : !llvm.ptr) allocator(%alloc1 : i32)
  omp.allocate_free (%arg0 : !llvm.ptr) allocator(%alloc1 : i32)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test_allocate_allocator_only(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    omp.allocate_dir(%arg0 : !llvm.ptr) allocator(%0 : i32)
    omp.allocate_free(%arg0 : !llvm.ptr) allocator(%0 : i32)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "test_allocate_allocator_only", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    "omp.allocate_dir"(%arg0, %0) <{operandSegmentSizes = array<i32: 1, 1>}> : (!llvm.ptr, i32) -> ()
    "omp.allocate_free"(%arg0, %0) <{operandSegmentSizes = array<i32: 1, 1>}> : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept allocate_free_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "test_allocate_default", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.allocate_dir"(%arg0) <{operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "omp.allocate_free"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @test_allocate_default(%arg0: !llvm.ptr) {
    omp.allocate_dir(%arg0 : !llvm.ptr)
    omp.allocate_free( : )
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "test_allocate_default", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.allocate_dir"(%arg0) <{operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "omp.allocate_free"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
