module {
  func.func private @single_callsite_fn(%arg0: memref<i32>) -> memref<i32> {
    return {tag = "test_callsite"} %arg0 : memref<i32>
  }
  func.func @test_callsite() {
    %alloc = memref.alloc() : memref<i32>
    %c0_i32 = arith.constant 0 : i32
    memref.store %c0_i32, %alloc[] {tag_name = "a"} : memref<i32>
    %0 = call @single_callsite_fn(%alloc) : (memref<i32>) -> memref<i32>
    return
  }
  func.func private @single_return_site_fn(%arg0: memref<i32>) -> memref<i32> {
    %c0_i32 = arith.constant 0 : i32
    memref.store %c0_i32, %arg0[] {tag_name = "b"} : memref<i32>
    return %arg0 : memref<i32>
  }
  func.func @test_return_site(%arg0: memref<i32>) -> memref<i32> {
    %0 = call @single_return_site_fn(%arg0) : (memref<i32>) -> memref<i32>
    return {tag = "test_return_site"} %0 : memref<i32>
  }
  func.func private @multiple_callsite_fn(%arg0: memref<i32>) -> memref<i32> {
    return {tag = "test_multiple_callsites"} %arg0 : memref<i32>
  }
  func.func @test_multiple_callsites(%arg0: i32, %arg1: memref<i32>) -> memref<i32> {
    memref.store %arg0, %arg1[] {tag_name = "write0"} : memref<i32>
    %0 = call @multiple_callsite_fn(%arg1) : (memref<i32>) -> memref<i32>
    memref.store %arg0, %arg1[] {tag_name = "write1"} : memref<i32>
    %1 = call @multiple_callsite_fn(%arg1) : (memref<i32>) -> memref<i32>
    return %arg1 : memref<i32>
  }
  func.func private @multiple_return_site_fn(%arg0: i1, %arg1: i32, %arg2: memref<i32>) -> memref<i32> {
    cf.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    memref.store %arg1, %arg2[] {tag_name = "return0"} : memref<i32>
    return %arg2 : memref<i32>
  ^bb2:  // pred: ^bb0
    memref.store %arg1, %arg2[] {tag_name = "return1"} : memref<i32>
    return %arg2 : memref<i32>
  }
  func.func @test_multiple_return_sites(%arg0: i1, %arg1: i32, %arg2: memref<i32>) -> memref<i32> {
    %0 = call @multiple_return_site_fn(%arg0, %arg1, %arg2) : (i1, i32, memref<i32>) -> memref<i32>
    return {tag = "test_multiple_return_sites"} %0 : memref<i32>
  }
}

// -----
module {
  func.func private @void_return(%arg0: memref<i32>) {
    return
  }
  func.func @test_call_void_return() {
    %alloc = memref.alloc() : memref<i32>
    %c0_i32 = arith.constant 0 : i32
    memref.store %c0_i32, %alloc[] {tag_name = "write0"} : memref<i32>
    call @void_return(%alloc) : (memref<i32>) -> ()
    %0 = memref.load %alloc[] {tag = "after_call"} : memref<i32>
    return
  }
}

// -----
module {
  func.func private @void_return(memref<i32>)
  func.func @test_opaque_call_return() {
    %alloc = memref.alloc() : memref<i32>
    %c0_i32 = arith.constant 0 : i32
    memref.store %c0_i32, %alloc[] {tag_name = "write0"} : memref<i32>
    call @void_return(%alloc) : (memref<i32>) -> ()
    %0 = memref.load %alloc[] {tag = "after_opaque_call"} : memref<i32>
    return
  }
}

