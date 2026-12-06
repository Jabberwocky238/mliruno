module {
  func.func @omp_target_update_map_iterated(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr {name = ""}
    %1 = omp.iterator(%arg4: index) = (%arg0 to %arg1 step %arg2) {
      %2 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr {name = ""}
      omp.yield(%2 : !llvm.ptr)
    } -> !omp.iterated<!llvm.ptr>
    omp.target_update map_entries(%0 : !llvm.ptr) map_iterated(%1 : !omp.iterated<!llvm.ptr>)
    return
  }
}

// -----
module {
  func.func @omp_target_enter_data_map_iterated(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    %0 = omp.iterator(%arg4: index) = (%arg0 to %arg1 step %arg2) {
      %1 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr {name = ""}
      omp.yield(%1 : !llvm.ptr)
    } -> !omp.iterated<!llvm.ptr>
    omp.target_enter_data map_iterated(%0 : !omp.iterated<!llvm.ptr>)
    return
  }
}

// -----
module {
  func.func @omp_target_exit_data_map_iterated(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    %0 = omp.iterator(%arg4: index) = (%arg0 to %arg1 step %arg2) {
      %1 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(from) capture(ByRef) -> !llvm.ptr {name = ""}
      omp.yield(%1 : !llvm.ptr)
    } -> !omp.iterated<!llvm.ptr>
    omp.target_exit_data map_iterated(%0 : !omp.iterated<!llvm.ptr>)
    return
  }
}

// -----
module {
  func.func @omp_target_data_map_iterated(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    %1 = omp.iterator(%arg4: index) = (%arg0 to %arg1 step %arg2) {
      %2 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
      omp.yield(%2 : !llvm.ptr)
    } -> !omp.iterated<!llvm.ptr>
    omp.target_data map_entries(%0 : !llvm.ptr) map_iterated(%1 : !omp.iterated<!llvm.ptr>) {
    }
    return
  }
}

// -----
module {
  func.func @omp_target_map_iterated(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    %1 = omp.iterator(%arg4: index) = (%arg0 to %arg1 step %arg2) {
      %2 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
      omp.yield(%2 : !llvm.ptr)
    } -> !omp.iterated<!llvm.ptr>
    omp.target kernel_type(generic) map_iterated(%1 : !omp.iterated<!llvm.ptr>) map_entries(%0 -> %arg4 : !llvm.ptr) {
      omp.terminator
    }
    return
  }
}

