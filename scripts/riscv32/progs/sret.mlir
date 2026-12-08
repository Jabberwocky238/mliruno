module {
  // 放不进返回寄存器的结构体：降级成隐藏的第一个参数（a0 = 结果地址）
  llvm.func @mk(%a: i32, %b: i64, %c: f64) -> !llvm.struct<(i32, i64, f64, array<2 x i32>)> {
    %u = llvm.mlir.undef : !llvm.struct<(i32, i64, f64, array<2 x i32>)>
    %s0 = llvm.insertvalue %a, %u[0] : !llvm.struct<(i32, i64, f64, array<2 x i32>)>
    %s1 = llvm.insertvalue %b, %s0[1] : !llvm.struct<(i32, i64, f64, array<2 x i32>)>
    %s2 = llvm.insertvalue %c, %s1[2] : !llvm.struct<(i32, i64, f64, array<2 x i32>)>
    %k = llvm.mlir.constant(7 : i32) : i32
    %m = llvm.mul %a, %k : i32
    %s3 = llvm.insertvalue %m, %s2[3, 0] : !llvm.struct<(i32, i64, f64, array<2 x i32>)>
    %n = llvm.sub %k, %a : i32
    %s4 = llvm.insertvalue %n, %s3[3, 1] : !llvm.struct<(i32, i64, f64, array<2 x i32>)>
    llvm.return %s4 : !llvm.struct<(i32, i64, f64, array<2 x i32>)>
  }

  llvm.func @mk_c(i32, i64) -> !llvm.struct<(i32, i64, f64, array<2 x i32>)>

  // 调用方：帧里给结果槽，各字段从槽里取
  llvm.func @use_mk(%a: i32, %b: i64) -> i64 {
    %s = llvm.call @mk_c(%a, %b) : (i32, i64) -> !llvm.struct<(i32, i64, f64, array<2 x i32>)>
    %x = llvm.extractvalue %s[0] : !llvm.struct<(i32, i64, f64, array<2 x i32>)>
    %y = llvm.extractvalue %s[1] : !llvm.struct<(i32, i64, f64, array<2 x i32>)>
    %z = llvm.extractvalue %s[2] : !llvm.struct<(i32, i64, f64, array<2 x i32>)>
    %w = llvm.extractvalue %s[3, 1] : !llvm.struct<(i32, i64, f64, array<2 x i32>)>
    %x64 = llvm.sext %x : i32 to i64
    %w64 = llvm.sext %w : i32 to i64
    %z64 = llvm.fptosi %z : f64 to i64
    %t0 = llvm.add %x64, %y : i64
    %t1 = llvm.mul %t0, %w64 : i64
    %t2 = llvm.add %t1, %z64 : i64
    llvm.return %t2 : i64
  }

  // 变参被调方：va_start / va_arg / va_copy / va_end
  llvm.func @vsum2(%n: i32, ...) -> i64 {
    %one = llvm.mlir.constant(1 : i32) : i32
    %ap = llvm.alloca %one x !llvm.ptr : (i32) -> !llvm.ptr
    %aq = llvm.alloca %one x !llvm.ptr : (i32) -> !llvm.ptr
    llvm.intr.vastart %ap : !llvm.ptr
    %a = llvm.va_arg %ap : (!llvm.ptr) -> i32
    llvm.intr.vacopy %ap to %aq : !llvm.ptr, !llvm.ptr
    %b = llvm.va_arg %ap : (!llvm.ptr) -> i64
    %c = llvm.va_arg %ap : (!llvm.ptr) -> f64
    %d = llvm.va_arg %ap : (!llvm.ptr) -> i32
    // 从拷贝处再取一次 b
    %b2 = llvm.va_arg %aq : (!llvm.ptr) -> i64
    llvm.intr.vaend %aq : !llvm.ptr
    llvm.intr.vaend %ap : !llvm.ptr
    %n64 = llvm.sext %n : i32 to i64
    %a64 = llvm.sext %a : i32 to i64
    %d64 = llvm.sext %d : i32 to i64
    %c64 = llvm.fptosi %c : f64 to i64
    %k = llvm.mlir.constant(1000 : i64) : i64
    %t0 = llvm.mul %n64, %k : i64
    %t1 = llvm.add %t0, %a64 : i64
    %t2 = llvm.add %t1, %b : i64
    %t3 = llvm.add %t2, %c64 : i64
    %t4 = llvm.mul %d64, %k : i64
    %t5 = llvm.sub %t3, %t4 : i64
    %t6 = llvm.xor %t5, %b2 : i64
    llvm.return %t6 : i64
  }
}
