module {
  llvm.func @foo(%arg0: !llvm.ptr {llvm.noalias}, %arg1: !llvm.ptr {llvm.noalias}) {
    %0 = llvm.mlir.constant(5 : i64) : i64
    %1 = llvm.load %arg1 {alignment = 4 : i64} : !llvm.ptr -> f32
    %2 = llvm.getelementptr inbounds %arg0[%0] : (!llvm.ptr, i64) -> !llvm.ptr, f32
    llvm.store %1, %2 {alignment = 4 : i64} : f32, !llvm.ptr
    llvm.return
  }
  llvm.func @bar(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    llvm.call @foo(%arg0, %arg2) : (!llvm.ptr, !llvm.ptr) -> ()
    llvm.return
  }
}

// -----
module {
  llvm.func @foo(%arg0: !llvm.ptr {llvm.noalias}, %arg1: !llvm.ptr) {
    %0 = llvm.mlir.constant(5 : i64) : i64
    %1 = llvm.load %arg0 {alignment = 4 : i64} : !llvm.ptr -> f32
    %2 = llvm.getelementptr inbounds %arg1[%0] : (!llvm.ptr, i64) -> !llvm.ptr, f32
    llvm.store %1, %2 {alignment = 4 : i64} : f32, !llvm.ptr
    llvm.return
  }
  llvm.func @missing_noalias_on_one_ptr(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    llvm.call @foo(%arg0, %arg2) : (!llvm.ptr, !llvm.ptr) -> ()
    llvm.return
  }
}

// -----
module {
  llvm.func @might_return_arg_derived(!llvm.ptr) -> !llvm.ptr
  llvm.func @foo(%arg0: !llvm.ptr {llvm.noalias}, %arg1: !llvm.ptr {llvm.noalias}) {
    %0 = llvm.mlir.constant(5 : i64) : i32
    %1 = llvm.call @might_return_arg_derived(%arg0) : (!llvm.ptr) -> !llvm.ptr
    llvm.store %0, %1 : i32, !llvm.ptr
    llvm.return
  }
  llvm.func @bar(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    llvm.call @foo(%arg0, %arg2) : (!llvm.ptr, !llvm.ptr) -> ()
    llvm.return
  }
}

// -----
module {
  llvm.func @random() -> i1
  llvm.func @block_arg(%arg0: !llvm.ptr {llvm.noalias}, %arg1: !llvm.ptr {llvm.noalias}) {
    %0 = llvm.mlir.constant(5 : i64) : i32
    %1 = llvm.call @random() : () -> i1
    llvm.cond_br %1, ^bb1(%arg0 : !llvm.ptr), ^bb1(%arg1 : !llvm.ptr)
  ^bb1(%2: !llvm.ptr):  // 2 preds: ^bb0, ^bb0
    llvm.store %0, %2 : i32, !llvm.ptr
    llvm.return
  }
  llvm.func @bar(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    llvm.call @block_arg(%arg0, %arg2) : (!llvm.ptr, !llvm.ptr) -> ()
    llvm.return
  }
}

// -----
module {
  llvm.func @random() -> i1
  llvm.func @block_arg(%arg0: !llvm.ptr {llvm.noalias}, %arg1: !llvm.ptr {llvm.noalias}) {
    %0 = llvm.mlir.constant(5 : i64) : i32
    %1 = llvm.mlir.constant(1 : i64) : i64
    %2 = llvm.alloca %1 x i32 : (i64) -> !llvm.ptr
    %3 = llvm.call @random() : () -> i1
    llvm.cond_br %3, ^bb1(%arg0 : !llvm.ptr), ^bb1(%2 : !llvm.ptr)
  ^bb1(%4: !llvm.ptr):  // 2 preds: ^bb0, ^bb0
    llvm.store %0, %4 : i32, !llvm.ptr
    llvm.return
  }
  llvm.func @bar(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    llvm.call @block_arg(%arg0, %arg2) : (!llvm.ptr, !llvm.ptr) -> ()
    llvm.return
  }
}

// -----
module {
  llvm.func @unknown() -> !llvm.ptr
  llvm.func @random() -> i1
  llvm.func @unknown_object(%arg0: !llvm.ptr {llvm.noalias}, %arg1: !llvm.ptr {llvm.noalias}) {
    %0 = llvm.mlir.constant(5 : i64) : i32
    %1 = llvm.call @random() : () -> i1
    %2 = llvm.call @unknown() : () -> !llvm.ptr
    llvm.cond_br %1, ^bb1(%arg0 : !llvm.ptr), ^bb1(%2 : !llvm.ptr)
  ^bb1(%3: !llvm.ptr):  // 2 preds: ^bb0, ^bb0
    llvm.store %0, %3 : i32, !llvm.ptr
    llvm.return
  }
  llvm.func @bar(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    llvm.call @unknown_object(%arg0, %arg2) : (!llvm.ptr, !llvm.ptr) -> ()
    llvm.return
  }
}

// -----
module {
  llvm.func @supported_operations(%arg0: !llvm.ptr {llvm.noalias}, %arg1: !llvm.ptr {llvm.noalias}) {
    %0 = llvm.mlir.constant(5 : i64) : i32
    llvm.store %0, %arg1 : i32, !llvm.ptr
    %1 = llvm.load %arg1 : !llvm.ptr -> i32
    "llvm.intr.memcpy"(%arg0, %arg1, %1) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memmove"(%arg0, %arg1, %1) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memcpy.inline"(%arg0, %arg1) <{isVolatile = false, len = 4 : i32}> : (!llvm.ptr, !llvm.ptr) -> ()
    %2 = llvm.trunc %0 : i32 to i8
    "llvm.intr.memset"(%arg0, %2, %1) <{isVolatile = false}> : (!llvm.ptr, i8, i32) -> ()
    %3 = llvm.cmpxchg %arg0, %0, %1 seq_cst seq_cst : !llvm.ptr, i32
    %4 = llvm.atomicrmw add %arg0, %0 seq_cst : !llvm.ptr, i32
    llvm.return
  }
  llvm.func @bar(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    llvm.call @supported_operations(%arg0, %arg2) : (!llvm.ptr, !llvm.ptr) -> ()
    llvm.return
  }
}

// -----
module {
  llvm.func @foo(i32)
  llvm.func @func(%arg0: !llvm.ptr {llvm.noalias}, %arg1: !llvm.ptr) {
    %0 = llvm.load %arg1 : !llvm.ptr -> i1
    %1 = llvm.getelementptr inbounds %arg0[1] : (!llvm.ptr) -> !llvm.ptr, f32
    %2 = llvm.select %0, %arg0, %1 : i1, !llvm.ptr
    %3 = llvm.load %2 : !llvm.ptr -> i32
    llvm.call @foo(%3) : (i32) -> ()
    llvm.return
  }
  llvm.func @selects(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    llvm.call @func(%arg0, %arg1) : (!llvm.ptr, !llvm.ptr) -> ()
    llvm.return
  }
}

// -----
module {
  llvm.func @foo(i32)
  llvm.func @func(%arg0: i1, %arg1: !llvm.ptr {llvm.noalias}, %arg2: !llvm.ptr) {
    %0 = llvm.select %arg0, %arg1, %arg2 : i1, !llvm.ptr
    %1 = llvm.load %0 : !llvm.ptr -> i32
    llvm.call @foo(%1) : (i32) -> ()
    llvm.return
  }
  llvm.func @multi_ptr_select(%arg0: i1, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    llvm.call @func(%arg0, %arg1, %arg2) : (i1, !llvm.ptr, !llvm.ptr) -> ()
    llvm.return
  }
}

