"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "byval_2_000_000_000", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 2000000000 : i64}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "llvm.alloca"(%1) <{alignment = 4 : i64, elem_type = !llvm.array<1000 x array<1000 x array<500 x i32>>>}> : (i64) -> !llvm.ptr
    "llvm.intr.memcpy"(%2, %arg1, %0) <{arg_attrs = [{llvm.align = 4 : i64}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{llvm.byval = !llvm.array<1000 x array<1000 x array<500 x i32>>>}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "with_byval_arg", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

// -----
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "byval_8_000_000_000", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 8000000000 : i64}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "llvm.alloca"(%1) <{alignment = 4 : i64, elem_type = !llvm.array<2000 x array<2000 x array<500 x i32>>>}> : (i64) -> !llvm.ptr
    "llvm.intr.memcpy"(%2, %arg1, %0) <{arg_attrs = [{llvm.align = 4 : i64}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{llvm.byval = !llvm.array<2000 x array<2000 x array<500 x i32>>>}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "with_byval_arg", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

