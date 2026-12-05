#loc3 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":5:8)
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> () loc(#loc1)
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{llvm.byval = f64}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "with_byval_arg", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":5:8)):
    "llvm.return"() : () -> () loc(#loc4)
  }) : () -> () loc(#loc2)
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_byval", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 8 : i64}> : () -> i64 loc(#loc6)
    %1 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64 loc(#loc6)
    %2 = "llvm.alloca"(%1) <{alignment = 8 : i64, elem_type = f64}> : (i64) -> !llvm.ptr loc(#loc6)
    %3 = "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> !llvm.ptr loc(#loc6)
    "llvm.intr.memcpy"(%2, %3, %0) <{arg_attrs = [{llvm.align = 8 : i64}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i64) -> () loc(#loc6)
    "llvm.return"() : () -> () loc(#loc7)
  }) : () -> () loc(#loc5)
}) : () -> () loc(#loc)
#loc = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":1:1)
#loc1 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":2:3)
#loc2 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":4:3)
#loc4 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":6:5)
#loc5 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":8:3)
#loc6 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":9:10)
#loc7 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":11:5)

