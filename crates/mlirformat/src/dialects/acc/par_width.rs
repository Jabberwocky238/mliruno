#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.par_width`: Specify parallel width for a GPU dimension
///
/// The `acc.par_width` operation specifies the parallel width for a
/// given GPU parallel dimension. It is used as an input to
/// `acc.compute_region` to define the launch configuration.
///
/// The optional `launchArg` operand provides a known width value. When
/// absent, the width is unknown and must be determined later (either at
/// compile time by analysis or at runtime).
///
/// Examples:
///
/// ```mlir
/// // Known width from SSA value
/// %w1 = acc.par_width %vector_len {par_dim = #acc.par_dim<thread_x>}
///
/// // Unknown width (to be computed later)
/// %w2 = acc.par_width {par_dim = #acc.par_dim<block_x>}
/// ```
#[mlir::op(
    "acc.par_width",
    format = "($launchArg^)? attr-dict",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Index]),
    types(
        "launchArg" = Tp::Index,
        "output" = Tp::Index
    )
)]
pub struct ParWidthOp<'a> {
    #[slot(launch_arg_ty, name = "launchArg")]
    pub launch_arg: Vec<ValueId>,
    #[attr(dialect = "acc.par_dim")]
    pub par_dim: Attribute<'a>,
    #[dtype(is = index)]
    pub launch_arg_ty: Type<'a>,
    #[dtype(is = index)]
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept par_width_accept_0 {
            input: r#"func.func @compute_region_launch_only() {
  %c32 = arith.constant 32 : index
  %w0 = acc.par_width %c32 {par_dim = #acc.par_dim<thread_x>}
  acc.compute_region launch(%arg0 = %w0) {
    acc.yield
  } {origin = "acc.parallel"}
  return
}
"#,
            custom: r#"module {
  func.func @compute_region_launch_only() {
    %c32 = arith.constant 32 : index
    %0 = acc.par_width %c32 {par_dim = #acc.par_dim<thread_x>}
    acc.compute_region launch(%arg0 = %0) {
      acc.yield
    } {origin = "acc.parallel"}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "compute_region_launch_only"}> ({
    %0 = "arith.constant"() <{value = 32 : index}> : () -> index
    %1 = "acc.par_width"(%0) <{par_dim = #acc.par_dim<thread_x>}> : (index) -> index
    "acc.compute_region"(%1) <{operandSegmentSizes = array<i32: 1, 0, 0>, origin = "acc.parallel"}> ({
    ^bb0(%arg0: index):
      "acc.yield"() : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept par_width_accept_1 {
            input: r#"func.func @compute_region_with_results() -> i32 {
  %w0 = acc.par_width {par_dim = #acc.par_dim<thread_x>}
  %0 = acc.compute_region launch(%arg0 = %w0) -> i32 {
    %c0_i32 = arith.constant 0 : i32
    acc.yield %c0_i32 : i32
  } {origin = "acc.parallel"}
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @compute_region_with_results() -> i32 {
    %0 = acc.par_width {par_dim = #acc.par_dim<thread_x>}
    %1 = acc.compute_region launch(%arg0 = %0) -> i32 {
      %c0_i32 = arith.constant 0 : i32
      acc.yield %c0_i32 : i32
    } {origin = "acc.parallel"}
    return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "compute_region_with_results"}> ({
    %0 = "acc.par_width"() <{par_dim = #acc.par_dim<thread_x>}> : () -> index
    %1 = "acc.compute_region"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0>, origin = "acc.parallel"}> ({
    ^bb0(%arg0: index):
      %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      "acc.yield"(%2) : (i32) -> ()
    }) : (index) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept par_width_accept_2 {
            input: r#"func.func @worker_loop() {
  %c4 = arith.constant 4 : index
  acc.kernel_environment {
    %w0 = acc.par_width %c4 {par_dim = #acc.par_dim<thread_y>}
    acc.compute_region launch(%arg0 = %w0) {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %c8 = arith.constant 8 : index
      scf.parallel (%iv) = (%c0) to (%c8) step (%c1) {
        scf.reduce
      } {acc.par_dims = #acc<par_dims[thread_y]>}
      acc.yield
    } {origin = "acc.parallel"}
  }
  return
}
"#,
            custom: r#"module {
  func.func @worker_loop() {
    %c4 = arith.constant 4 : index
    acc.kernel_environment {
      %0 = acc.par_width %c4 {par_dim = #acc.par_dim<thread_y>}
      acc.compute_region launch(%arg0 = %0) {
        %c0 = arith.constant 0 : index
        %c1 = arith.constant 1 : index
        %c8 = arith.constant 8 : index
        scf.parallel (%arg1) = (%c0) to (%c8) step (%c1) {
          scf.reduce 
        } {acc.par_dims = #acc<par_dims[thread_y]>}
        acc.yield
      } {origin = "acc.parallel"}
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "worker_loop"}> ({
    %0 = "arith.constant"() <{value = 4 : index}> : () -> index
    "acc.kernel_environment"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      %1 = "acc.par_width"(%0) <{par_dim = #acc.par_dim<thread_y>}> : (index) -> index
      "acc.compute_region"(%1) <{operandSegmentSizes = array<i32: 1, 0, 0>, origin = "acc.parallel"}> ({
      ^bb0(%arg0: index):
        %2 = "arith.constant"() <{value = 0 : index}> : () -> index
        %3 = "arith.constant"() <{value = 1 : index}> : () -> index
        %4 = "arith.constant"() <{value = 8 : index}> : () -> index
        "scf.parallel"(%2, %4, %3) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
        ^bb0(%arg1: index):
          "scf.reduce"() : () -> ()
        }) {acc.par_dims = #acc<par_dims[thread_y]>} : (index, index, index) -> ()
        "acc.yield"() : () -> ()
      }) : (index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
