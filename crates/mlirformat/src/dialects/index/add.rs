use super::*;

#[mlir::op(
    "index.add",
    format = "$lhs `,` $rhs attr-dict",
    results(ty),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative
    ),
    effects(),
    kinds(
        operands = [
            K::Index,
            K::Index
        ],
        results = [K::Index]
    ),
    types(
        "lhs" = Tp::Index,
        "rhs" = Tp::Index,
        "result" = Tp::Index
    )
)]
pub struct AddOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept add_accept_0 {
            input: r#"func.func @forward() {
  %c0 = arith.constant 0 : index
  %c32 = arith.constant 32 : index
  %c1 = arith.constant 1 : index

  scf.for %arg2 = %c0 to %c32 step %c1 {
      %1 = index.add %arg2, %arg2
  }
  return
}
"#,
            custom: r#"module {
  func.func @forward() {
    %c0 = arith.constant 0 : index
    %c32 = arith.constant 32 : index
    %c1 = arith.constant 1 : index
    scf.for %arg0 = %c0 to %c32 step %c1 {
      %0 = index.add %arg0, %arg0
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "forward"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 32 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    "scf.for"(%0, %1, %2) ({
    ^bb0(%arg0: index):
      %3 = "index.add"(%arg0, %arg0) : (index, index) -> index
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept add_accept_1 {
            input: r#"gpu.module @nvvm_module [#nvvm.target] {
  func.func @kernel_0() -> index {
    %tIdX = gpu.thread_id x
    %laneId = gpu.lane_id
    %sum = index.add %tIdX, %laneId
    func.return %sum : index
  }

  gpu.func @kernel_1(%arg0 : memref<f32, #gpu.address_space<global>>) kernel attributes {known_block_size = array<i32: 128, 1, 1>} {
    gpu.return
  }
}

gpu.module @nvvm_module_2 {
  func.func @kernel_0() -> index {
    %tIdX = gpu.thread_id x
    %laneId = gpu.lane_id
    %sum = index.add %tIdX, %laneId
    func.return %sum : index
  }

  gpu.func @kernel_1(%arg0 : memref<f32, #gpu.address_space<global>>) kernel attributes {known_block_size = array<i32: 128, 1, 1>} {
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @nvvm_module [#nvvm.target] {
    func.func @kernel_0() -> index {
      %thread_id_x = gpu.thread_id x
      %0 = gpu.lane_id
      %1 = index.add %thread_id_x, %0
      return %1 : index
    }
    gpu.func @kernel_1(%arg0: memref<f32, #gpu.address_space<global>>) kernel attributes {known_block_size = array<i32: 128, 1, 1>} {
      gpu.return
    }
  }
  gpu.module @nvvm_module_2 {
    func.func @kernel_0() -> index {
      %thread_id_x = gpu.thread_id x
      %0 = gpu.lane_id
      %1 = index.add %thread_id_x, %0
      return %1 : index
    }
    gpu.func @kernel_1(%arg0: memref<f32, #gpu.address_space<global>>) kernel attributes {known_block_size = array<i32: 128, 1, 1>} {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "nvvm_module", targets = [#nvvm.target]}> ({
    "func.func"() <{function_type = () -> index, sym_name = "kernel_0"}> ({
      %3 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %4 = "gpu.lane_id"() : () -> index
      %5 = "index.add"(%3, %4) : (index, index) -> index
      "func.return"(%5) : (index) -> ()
    }) : () -> ()
    "gpu.func"() <{function_type = (memref<f32, #gpu.address_space<global>>) -> (), kernel, known_block_size = array<i32: 128, 1, 1>}> ({
    ^bb0(%arg1: memref<f32, #gpu.address_space<global>>):
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel_1"} : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "nvvm_module_2"}> ({
    "func.func"() <{function_type = () -> index, sym_name = "kernel_0"}> ({
      %0 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.lane_id"() : () -> index
      %2 = "index.add"(%0, %1) : (index, index) -> index
      "func.return"(%2) : (index) -> ()
    }) : () -> ()
    "gpu.func"() <{function_type = (memref<f32, #gpu.address_space<global>>) -> (), kernel, known_block_size = array<i32: 128, 1, 1>}> ({
    ^bb0(%arg0: memref<f32, #gpu.address_space<global>>):
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel_1"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept add_accept_2 {
            input: r#"func.func @basic(%a: index, %b: index) {
  %0 = index.add %a, %b
  %1 = index.sub %a, %b
  %2 = index.mul %a, %b
  %3 = index.divs %a, %b
  %4 = index.divu %a, %b
  %5 = index.rems %a, %b
  %6 = index.remu %a, %b
  %7 = index.maxs %a, %b
  %8 = index.maxu %a, %b
  %9 = index.mins %a, %b
  %10 = index.minu %a, %b
  %11 = index.shl %a, %b
  %12 = index.shrs %a, %b
  %13 = index.shru %a, %b
  %14 = index.and %a, %b
  %15 = index.or %a, %b
  %16 = index.xor %a, %b
  return
}

func.func @cmp(%a : index, %b : index) {
  %0 = index.cmp eq(%a, %b)
  return
}

func.func @ceildivs(%n: index, %m: index) -> index {
  %result = index.ceildivs %n, %m
  return %result : index
}

func.func @ceildivu(%n: index, %m: index) -> index {
  %result = index.ceildivu %n, %m
  return %result : index
}
"#,
            custom: r#"module {
  func.func @basic(%arg0: index, %arg1: index) {
    %0 = index.add %arg0, %arg1
    %1 = index.sub %arg0, %arg1
    %2 = index.mul %arg0, %arg1
    %3 = index.divs %arg0, %arg1
    %4 = index.divu %arg0, %arg1
    %5 = index.rems %arg0, %arg1
    %6 = index.remu %arg0, %arg1
    %7 = index.maxs %arg0, %arg1
    %8 = index.maxu %arg0, %arg1
    %9 = index.mins %arg0, %arg1
    %10 = index.minu %arg0, %arg1
    %11 = index.shl %arg0, %arg1
    %12 = index.shrs %arg0, %arg1
    %13 = index.shru %arg0, %arg1
    %14 = index.and %arg0, %arg1
    %15 = index.or %arg0, %arg1
    %16 = index.xor %arg0, %arg1
    return
  }
  func.func @cmp(%arg0: index, %arg1: index) {
    %0 = index.cmp eq(%arg0, %arg1)
    return
  }
  func.func @ceildivs(%arg0: index, %arg1: index) -> index {
    %0 = index.ceildivs %arg0, %arg1
    return %0 : index
  }
  func.func @ceildivu(%arg0: index, %arg1: index) -> index {
    %0 = index.ceildivu %arg0, %arg1
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "basic"}> ({
  ^bb0(%arg6: index, %arg7: index):
    %3 = "index.add"(%arg6, %arg7) : (index, index) -> index
    %4 = "index.sub"(%arg6, %arg7) : (index, index) -> index
    %5 = "index.mul"(%arg6, %arg7) : (index, index) -> index
    %6 = "index.divs"(%arg6, %arg7) : (index, index) -> index
    %7 = "index.divu"(%arg6, %arg7) : (index, index) -> index
    %8 = "index.rems"(%arg6, %arg7) : (index, index) -> index
    %9 = "index.remu"(%arg6, %arg7) : (index, index) -> index
    %10 = "index.maxs"(%arg6, %arg7) : (index, index) -> index
    %11 = "index.maxu"(%arg6, %arg7) : (index, index) -> index
    %12 = "index.mins"(%arg6, %arg7) : (index, index) -> index
    %13 = "index.minu"(%arg6, %arg7) : (index, index) -> index
    %14 = "index.shl"(%arg6, %arg7) : (index, index) -> index
    %15 = "index.shrs"(%arg6, %arg7) : (index, index) -> index
    %16 = "index.shru"(%arg6, %arg7) : (index, index) -> index
    %17 = "index.and"(%arg6, %arg7) : (index, index) -> index
    %18 = "index.or"(%arg6, %arg7) : (index, index) -> index
    %19 = "index.xor"(%arg6, %arg7) : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "cmp"}> ({
  ^bb0(%arg4: index, %arg5: index):
    %2 = "index.cmp"(%arg4, %arg5) <{pred = #index<cmp_predicate eq>}> : (index, index) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> index, sym_name = "ceildivs"}> ({
  ^bb0(%arg2: index, %arg3: index):
    %1 = "index.ceildivs"(%arg2, %arg3) : (index, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> index, sym_name = "ceildivu"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "index.ceildivu"(%arg0, %arg1) : (index, index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
