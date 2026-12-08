module {
  memref.global "private" constant @tbl : memref<8xi32> = dense<[3, 1, 4, 1, 5, 9, 2, 6]>
  memref.global "private" @buf : memref<4x5xi16> = dense<0>

  func.func @mem(%n: i32) -> i32 {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %c5 = arith.constant 5 : index
    %c8 = arith.constant 8 : index
    %c3x = arith.constant 3 : index
    %k31 = arith.constant 31 : i32
    %t = memref.get_global @tbl : memref<8xi32>
    %b = memref.get_global @buf : memref<4x5xi16>
    %a = memref.alloca() : memref<8xi32>
    %z = arith.constant 0 : i32
    scf.for %i = %c0 to %c8 step %c1 {
      %v = memref.load %t[%i] : memref<8xi32>
      %ii = arith.index_cast %i : index to i32
      %w = arith.muli %v, %n : i32
      %x = arith.addi %w, %ii : i32
      memref.store %x, %a[%i] : memref<8xi32>
    }
    scf.for %i = %c0 to %c4 step %c1 {
      scf.for %j = %c0 to %c5 step %c1 {
        %ij = arith.addi %i, %j : index
        %k = arith.remui %ij, %c8 : index
        %v = memref.load %a[%k] : memref<8xi32>
        %h = arith.trunci %v : i32 to i16
        memref.store %h, %b[%i, %j] : memref<4x5xi16>
      }
    }
    %s = memref.subview %b[1, 1] [2, 3] [1, 1] : memref<4x5xi16> to memref<2x3xi16, strided<[5, 1], offset: 6>>
    %r = scf.for %i = %c0 to %c1 step %c1 iter_args(%acc = %z) -> (i32) {
      %c2 = arith.constant 2 : index
      %c3 = arith.constant 3 : index
      %q = scf.for %p = %c0 to %c2 step %c1 iter_args(%a2 = %acc) -> (i32) {
        %q2 = scf.for %o = %c0 to %c3 step %c1 iter_args(%a3 = %a2) -> (i32) {
          %v = memref.load %s[%p, %o] : memref<2x3xi16, strided<[5, 1], offset: 6>>
          %ve = arith.extsi %v : i16 to i32
          %m = arith.muli %a3, %k31 : i32
          %y = arith.addi %m, %ve : i32
          scf.yield %y : i32
        }
        scf.yield %q2 : i32
      }
      scf.yield %q : i32
    }
    %last = memref.load %b[%c3x, %c4] : memref<4x5xi16>
    %le = arith.extsi %last : i16 to i32
    %res = arith.xori %r, %le : i32
    return %res : i32
  }
}
