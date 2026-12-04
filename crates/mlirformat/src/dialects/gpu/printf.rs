#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.printf`: Device-side printf, as in CUDA or OpenCL, for debugging
///
/// `gpu.printf` takes a literal format string `format` and an arbitrary number of
/// scalar arguments that should be printed.
///
/// The format string is a C-style printf string, subject to any restrictions
/// imposed by one's target platform.
#[mlir::op(
    "gpu.printf",
    format = "$format attr-dict (`,` $args^ `:` type($args))?",
    effects(write(op)),
    ods("format" = C::Str),
    types("args" = Tp::Or(&[
        Tp::Int(
            None,
            None
        ),
        Tp::Index,
        Tp::AnyFloat
    ]))
)]
pub struct PrintfOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub format: Attribute<'a>,
    pub args_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept printf_accept_0 {
            input: r#"gpu.module @test_module {
  gpu.func @test_printf(%arg0: i32) {
    gpu.printf "Hello: %d\n", %arg0 : i32
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    gpu.func @test_printf(%arg0: i32) {
      gpu.printf "Hello: %d\0A", %arg0 : i32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "gpu.func"() <{function_type = (i32) -> ()}> ({
    ^bb0(%arg0: i32):
      "gpu.printf"(%arg0) <{format = "Hello: %d\0A"}> : (i32) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "test_printf"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept printf_accept_1 {
            input: r#"gpu.module @fake_gpu_module_for_test {
builtin.module @test_module {

  llvm.func @test_printf(%arg0: i32) {
    gpu.printf "Hello: %d\n", %arg0 : i32
    llvm.return
  }
}
}
"#,
            custom: r#"module {
  gpu.module @fake_gpu_module_for_test {
    builtin.module @test_module {
      llvm.func @test_printf(%arg0: i32) {
        gpu.printf "Hello: %d\0A", %arg0 : i32
        llvm.return
      }
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "fake_gpu_module_for_test"}> ({
    "builtin.module"() <{sym_name = "test_module"}> ({
      "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "test_printf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
      ^bb0(%arg0: i32):
        "gpu.printf"(%arg0) <{format = "Hello: %d\0A"}> : (i32) -> ()
        "llvm.return"() : () -> ()
      }) : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept printf_accept_2 {
            input: r#"gpu.module @test_module {

  gpu.func @test_const_printf() {
    gpu.printf "Hello, world\n"
    gpu.return
  }


  gpu.func @test_printf(%arg0: i32) {
    gpu.printf "Hello: %d\n", %arg0 : i32
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    gpu.func @test_const_printf() {
      gpu.printf "Hello, world\0A"
      gpu.return
    }
    gpu.func @test_printf(%arg0: i32) {
      gpu.printf "Hello: %d\0A", %arg0 : i32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      "gpu.printf"() <{format = "Hello, world\0A"}> : () -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "test_const_printf"} : () -> ()
    "gpu.func"() <{function_type = (i32) -> ()}> ({
    ^bb0(%arg0: i32):
      "gpu.printf"(%arg0) <{format = "Hello: %d\0A"}> : (i32) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "test_printf"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
