module {
  llvm.func @vsum(i32, ...) -> i64

  // 变参调用：变参的浮点走整数寄存器，i64 / f64 放对齐的一对
  llvm.func @call_va(%n: i32, %x: f64, %y: i64, %z: i32) -> i64 {
    %c4 = llvm.mlir.constant(4 : i32) : i32
    %r = llvm.call @vsum(%c4, %z, %x, %y, %n) vararg(!llvm.func<i64 (i32, ...)>) : (i32, i32, f64, i64, i32) -> i64
    %c3 = llvm.mlir.constant(3 : i32) : i32
    %s = llvm.call @vsum(%c3, %x, %z, %y) vararg(!llvm.func<i64 (i32, ...)>) : (i32, f64, i32, i64) -> i64
    %t = llvm.add %r, %s : i64
    llvm.return %t : i64
  }
}
