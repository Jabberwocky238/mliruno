#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.return`: Terminator for GPU functions.
///
/// A terminator operation for regions that appear in the body of `gpu.func`
/// functions. The operands to the `gpu.return` are the result values returned
/// by an invocation of the `gpu.func`.
#[mlir::op(
    "gpu.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [crate::dialects::gpu::Func],
        IsTerminator
    ),
    effects(),
    types("operands" = Tp::Not(&Tp::Token))
)]
pub struct ReturnOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept return_accept_0 {
            input: r#"gpu.module @kernels {
  gpu.func @foo() kernel {
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @kernels {
    gpu.func @foo() kernel {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept return_accept_1 {
            input: r#"gpu.module @test_module {
  gpu.func @kernel_func() kernel {
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    gpu.func @kernel_func() kernel {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel_func"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept return_accept_2 {
            input: r#"gpu.module @kernel {
  gpu.func @func_without_any_attr(%arg0 : memref<f32> ) {
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @kernel {
    gpu.func @func_without_any_attr(%arg0: memref<f32>) {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{function_type = (memref<f32>) -> ()}> ({
    ^bb0(%arg0: memref<f32>):
      "gpu.return"() : () -> ()
    }) {sym_name = "func_without_any_attr"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept return_cover_0 {
            input: r#"gpu.module @test_module_34 {

  gpu.func @memref_signature(%m: memref<2xf32>, %f: f32) -> (memref<2xf32>, f32) {
    gpu.return %m, %f : memref<2xf32>, f32
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module_34 {
    gpu.func @memref_signature(%arg0: memref<2xf32>, %arg1: f32) -> (memref<2xf32>, f32) {
      gpu.return %arg0, %arg1 : memref<2xf32>, f32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module_34"}> ({
    "gpu.func"() <{function_type = (memref<2xf32>, f32) -> (memref<2xf32>, f32)}> ({
    ^bb0(%arg0: memref<2xf32>, %arg1: f32):
      "gpu.return"(%arg0, %arg1) : (memref<2xf32>, f32) -> ()
    }) {sym_name = "memref_signature"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
