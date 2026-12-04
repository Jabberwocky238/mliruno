#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.initialize_named_barrier`: Initialize a named barrier with a member count.
///
/// Initializes a named barrier object with the given number of participating
/// members (subgroups) and returns a handle to it. All members that will
/// synchronize on this barrier must be accounted for in the count.
///
/// ```mlir
/// %nb = gpu.initialize_named_barrier %num_members : i32 -> !gpu.named_barrier
/// ```
#[mlir::op(
    "gpu.initialize_named_barrier",
    format = "$member_count attr-dict `:` type($member_count) `->` type($result)",
    results(result),
    effects(alloc(op)),
    kinds(operands = [K::Integer]),
    types("member_count" = Tp::Int(
        Some(32),
        Some(Sign::Signless)
    ))
)]
pub struct InitializeNamedBarrierOp<'a> {
    #[slot(member_count_ty)]
    pub member_count: ValueId,
    #[dtype(is = i32)]
    pub member_count_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept initialize_named_barrier_accept_0 {
            input: r#"func.func @initialize_named_barrier(%member_count : i32) {
  %nb = gpu.initialize_named_barrier %member_count : i32 -> !gpu.named_barrier
  gpu.barrier named(%nb : !gpu.named_barrier)
  return
}
"#,
            custom: r#"module {
  func.func @initialize_named_barrier(%arg0: i32) {
    %0 = gpu.initialize_named_barrier %arg0 : i32 -> !gpu.named_barrier
    gpu.barrier named(%0 : !gpu.named_barrier)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "initialize_named_barrier"}> ({
  ^bb0(%arg0: i32):
    %0 = "gpu.initialize_named_barrier"(%arg0) : (i32) -> !gpu.named_barrier
    "gpu.barrier"(%0) <{scope = #gpu.barrier_scope<workgroup>}> : (!gpu.named_barrier) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept initialize_named_barrier_accept_1 {
            input: r#"func.func @named_barrier_with_memfence(%member_count : i32) {
  %nb = gpu.initialize_named_barrier %member_count : i32 -> !gpu.named_barrier
  gpu.barrier named(%nb : !gpu.named_barrier) memfence [#gpu.address_space<workgroup>]
  return
}
"#,
            custom: r#"module {
  func.func @named_barrier_with_memfence(%arg0: i32) {
    %0 = gpu.initialize_named_barrier %arg0 : i32 -> !gpu.named_barrier
    gpu.barrier named(%0 : !gpu.named_barrier) memfence [#gpu.address_space<workgroup>]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "named_barrier_with_memfence"}> ({
  ^bb0(%arg0: i32):
    %0 = "gpu.initialize_named_barrier"(%arg0) : (i32) -> !gpu.named_barrier
    "gpu.barrier"(%0) <{address_spaces = [#gpu.address_space<workgroup>], scope = #gpu.barrier_scope<workgroup>}> : (!gpu.named_barrier) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept initialize_named_barrier_accept_2 {
            input: r#"gpu.module @test_module {

func.func @named_barrier() {
  %member_count = arith.constant 4 : i32
  %nb = gpu.initialize_named_barrier %member_count : i32 -> !gpu.named_barrier
  gpu.barrier named(%nb : !gpu.named_barrier)
  func.return
}

func.func @two_named_barriers() {
  %c4 = arith.constant 4 : i32
  %c8 = arith.constant 8 : i32
  %nb0 = gpu.initialize_named_barrier %c4 : i32 -> !gpu.named_barrier
  %nb1 = gpu.initialize_named_barrier %c8 : i32 -> !gpu.named_barrier
  gpu.barrier named(%nb0 : !gpu.named_barrier)
  gpu.barrier named(%nb1 : !gpu.named_barrier)
  func.return
}

func.func @cluster_scope() {
  gpu.barrier scope <cluster>
  func.return
}


}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @named_barrier() {
      %c4_i32 = arith.constant 4 : i32
      %0 = gpu.initialize_named_barrier %c4_i32 : i32 -> !gpu.named_barrier
      gpu.barrier named(%0 : !gpu.named_barrier)
      return
    }
    func.func @two_named_barriers() {
      %c4_i32 = arith.constant 4 : i32
      %c8_i32 = arith.constant 8 : i32
      %0 = gpu.initialize_named_barrier %c4_i32 : i32 -> !gpu.named_barrier
      %1 = gpu.initialize_named_barrier %c8_i32 : i32 -> !gpu.named_barrier
      gpu.barrier named(%0 : !gpu.named_barrier)
      gpu.barrier named(%1 : !gpu.named_barrier)
      return
    }
    func.func @cluster_scope() {
      gpu.barrier scope <cluster>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = () -> (), sym_name = "named_barrier"}> ({
      %4 = "arith.constant"() <{value = 4 : i32}> : () -> i32
      %5 = "gpu.initialize_named_barrier"(%4) : (i32) -> !gpu.named_barrier
      "gpu.barrier"(%5) <{scope = #gpu.barrier_scope<workgroup>}> : (!gpu.named_barrier) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
    "func.func"() <{function_type = () -> (), sym_name = "two_named_barriers"}> ({
      %0 = "arith.constant"() <{value = 4 : i32}> : () -> i32
      %1 = "arith.constant"() <{value = 8 : i32}> : () -> i32
      %2 = "gpu.initialize_named_barrier"(%0) : (i32) -> !gpu.named_barrier
      %3 = "gpu.initialize_named_barrier"(%1) : (i32) -> !gpu.named_barrier
      "gpu.barrier"(%2) <{scope = #gpu.barrier_scope<workgroup>}> : (!gpu.named_barrier) -> ()
      "gpu.barrier"(%3) <{scope = #gpu.barrier_scope<workgroup>}> : (!gpu.named_barrier) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
    "func.func"() <{function_type = () -> (), sym_name = "cluster_scope"}> ({
      "gpu.barrier"() <{scope = #gpu.barrier_scope<cluster>}> : () -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
