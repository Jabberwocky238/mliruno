module {
  llvm.func @byval_2_000_000_000(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(2000000000 : i64) : i64
    %1 = llvm.mlir.constant(1 : i64) : i64
    %2 = llvm.alloca %1 x !llvm.array<1000 x array<1000 x array<500 x i32>>> {alignment = 4 : i64} : (i64) -> !llvm.ptr
    "llvm.intr.memcpy"(%2, %arg0, %0) <{arg_attrs = [{llvm.align = 4 : i64}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
    llvm.return
  }
  llvm.func @with_byval_arg(%arg0: !llvm.ptr {llvm.byval = !llvm.array<1000 x array<1000 x array<500 x i32>>>}) {
    llvm.return
  }
}

// -----
module {
  llvm.func @byval_8_000_000_000(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(8000000000 : i64) : i64
    %1 = llvm.mlir.constant(1 : i64) : i64
    %2 = llvm.alloca %1 x !llvm.array<2000 x array<2000 x array<500 x i32>>> {alignment = 4 : i64} : (i64) -> !llvm.ptr
    "llvm.intr.memcpy"(%2, %arg0, %0) <{arg_attrs = [{llvm.align = 4 : i64}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
    llvm.return
  }
  llvm.func @with_byval_arg(%arg0: !llvm.ptr {llvm.byval = !llvm.array<2000 x array<2000 x array<500 x i32>>>}) {
    llvm.return
  }
}

