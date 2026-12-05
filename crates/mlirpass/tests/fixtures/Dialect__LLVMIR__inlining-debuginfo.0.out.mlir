#loc3 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":5:8)
module {
  llvm.func @foo() -> !llvm.ptr loc(#loc1)
  llvm.func @with_byval_arg(%arg0: !llvm.ptr {llvm.byval = f64} loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":5:8)) {
    llvm.return loc(#loc4)
  } loc(#loc2)
  llvm.func @test_byval() {
    %0 = llvm.mlir.constant(8 : i64) : i64 loc(#loc6)
    %1 = llvm.mlir.constant(1 : i64) : i64 loc(#loc6)
    %2 = llvm.alloca %1 x f64 {alignment = 8 : i64} : (i64) -> !llvm.ptr loc(#loc6)
    %3 = llvm.call @foo() : () -> !llvm.ptr loc(#loc6)
    "llvm.intr.memcpy"(%2, %3, %0) <{arg_attrs = [{llvm.align = 8 : i64}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i64) -> () loc(#loc6)
    llvm.return loc(#loc7)
  } loc(#loc5)
} loc(#loc)
#loc = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":1:1)
#loc1 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":2:3)
#loc2 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":4:3)
#loc4 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":6:5)
#loc5 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":8:3)
#loc6 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":9:10)
#loc7 = loc("/Users/jw238/mliruno/crates/mlirpass/tests/fixtures/.Dialect__LLVMIR__inlining-debuginfo.0.chunk.mlir":11:5)

