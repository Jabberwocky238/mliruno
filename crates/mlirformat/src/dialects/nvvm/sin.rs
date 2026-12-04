#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.sin`: Sine (fast approximation)
///
/// Computes a fast approximation of the sine of the input value (in radians).
/// The `ftz` attribute, when set, flushes subnormal inputs and results to
/// sign-preserving zero.
///
/// For more information, see PTX ISA:
/// [sin](https://docs.nvidia.com/cuda/parallel-thread-execution/#floating-point-instructions-sin)
#[mlir::op(
    "nvvm.sin",
    format = "$src attr-dict `:` type($src)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    ods("ftz" = C::Bool),
    kinds(
        operands = [K::Float],
        results = [K::Float]
    ),
    types(
        "src" = Tp::Float(FloatKind::F32),
        "res" = Tp::Float(FloatKind::F32)
    )
)]
pub struct SinOp<'a> {
    #[slot(res)]
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    #[dtype(is = f32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sin_accept_0 {
            input: r#"func.func @nvvm_cos_f32(%arg0: f32) -> f32 {
  %0 = nvvm.cos %arg0 : f32
  return %0 : f32
}

func.func @nvvm_cos_ftz_f32(%arg0: f32) -> f32 {
  %0 = nvvm.cos %arg0 {ftz = true} : f32
  return %0 : f32
}

func.func @nvvm_sin_f32(%arg0: f32) -> f32 {
  %0 = nvvm.sin %arg0 : f32
  return %0 : f32
}

func.func @nvvm_sin_ftz_f32(%arg0: f32) -> f32 {
  %0 = nvvm.sin %arg0 {ftz = true} : f32
  return %0 : f32
}

func.func @nvvm_lg2_f32(%arg0: f32) -> f32 {
  %0 = nvvm.log2 %arg0 : f32
  return %0 : f32
}

func.func @nvvm_lg2_ftz_f32(%arg0: f32) -> f32 {
  %0 = nvvm.log2 %arg0 {ftz = true} : f32
  return %0 : f32
}

func.func @nvvm_ex2_f32(%arg0: f32) -> f32 {
  %0 = nvvm.ex2 %arg0 : f32
  return %0 : f32
}

func.func @nvvm_ex2_ftz_f32(%arg0: f32) -> f32 {
  %0 = nvvm.ex2 %arg0 {ftz = true} : f32
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @nvvm_cos_f32(%arg0: f32) -> f32 {
    %0 = nvvm.cos %arg0 : f32
    return %0 : f32
  }
  func.func @nvvm_cos_ftz_f32(%arg0: f32) -> f32 {
    %0 = nvvm.cos %arg0 {ftz = true} : f32
    return %0 : f32
  }
  func.func @nvvm_sin_f32(%arg0: f32) -> f32 {
    %0 = nvvm.sin %arg0 : f32
    return %0 : f32
  }
  func.func @nvvm_sin_ftz_f32(%arg0: f32) -> f32 {
    %0 = nvvm.sin %arg0 {ftz = true} : f32
    return %0 : f32
  }
  func.func @nvvm_lg2_f32(%arg0: f32) -> f32 {
    %0 = nvvm.log2 %arg0 : f32
    return %0 : f32
  }
  func.func @nvvm_lg2_ftz_f32(%arg0: f32) -> f32 {
    %0 = nvvm.log2 %arg0 {ftz = true} : f32
    return %0 : f32
  }
  func.func @nvvm_ex2_f32(%arg0: f32) -> f32 {
    %0 = nvvm.ex2 %arg0 : f32
    return %0 : f32
  }
  func.func @nvvm_ex2_ftz_f32(%arg0: f32) -> f32 {
    %0 = nvvm.ex2 %arg0 {ftz = true} : f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_cos_f32"}> ({
  ^bb0(%arg7: f32):
    %7 = "nvvm.cos"(%arg7) <{ftz = false}> : (f32) -> f32
    "func.return"(%7) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_cos_ftz_f32"}> ({
  ^bb0(%arg6: f32):
    %6 = "nvvm.cos"(%arg6) <{ftz = true}> : (f32) -> f32
    "func.return"(%6) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_sin_f32"}> ({
  ^bb0(%arg5: f32):
    %5 = "nvvm.sin"(%arg5) <{ftz = false}> : (f32) -> f32
    "func.return"(%5) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_sin_ftz_f32"}> ({
  ^bb0(%arg4: f32):
    %4 = "nvvm.sin"(%arg4) <{ftz = true}> : (f32) -> f32
    "func.return"(%4) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_lg2_f32"}> ({
  ^bb0(%arg3: f32):
    %3 = "nvvm.log2"(%arg3) <{ftz = false}> : (f32) -> f32
    "func.return"(%3) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_lg2_ftz_f32"}> ({
  ^bb0(%arg2: f32):
    %2 = "nvvm.log2"(%arg2) <{ftz = true}> : (f32) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_ex2_f32"}> ({
  ^bb0(%arg1: f32):
    %1 = "nvvm.ex2"(%arg1) <{ftz = false}> : (f32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_ex2_ftz_f32"}> ({
  ^bb0(%arg0: f32):
    %0 = "nvvm.ex2"(%arg0) <{ftz = true}> : (f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sin_accept_1 {
            input: r#"llvm.func @nvvm_sin(%arg0: f32) -> f32 {
  %0 = nvvm.sin %arg0 : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_sin_ftz(%arg0: f32) -> f32 {
  %0 = nvvm.sin %arg0 {ftz = true} : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_cos(%arg0: f32) -> f32 {
  %0 = nvvm.cos %arg0 : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_cos_ftz(%arg0: f32) -> f32 {
  %0 = nvvm.cos %arg0 {ftz = true} : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_lg2(%arg0: f32) -> f32 {
  %0 = nvvm.log2 %arg0 : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_lg2_ftz(%arg0: f32) -> f32 {
  %0 = nvvm.log2 %arg0 {ftz = true} : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_ex2(%arg0: f32) -> f32 {
  %0 = nvvm.ex2 %arg0 : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_ex2_ftz(%arg0: f32) -> f32 {
  %0 = nvvm.ex2 %arg0 {ftz = true} : f32
  llvm.return %0 : f32
}
"#,
            custom: r#"module {
  llvm.func @nvvm_sin(%arg0: f32) -> f32 {
    %0 = nvvm.sin %arg0 : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_sin_ftz(%arg0: f32) -> f32 {
    %0 = nvvm.sin %arg0 {ftz = true} : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_cos(%arg0: f32) -> f32 {
    %0 = nvvm.cos %arg0 : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_cos_ftz(%arg0: f32) -> f32 {
    %0 = nvvm.cos %arg0 {ftz = true} : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_lg2(%arg0: f32) -> f32 {
    %0 = nvvm.log2 %arg0 : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_lg2_ftz(%arg0: f32) -> f32 {
    %0 = nvvm.log2 %arg0 {ftz = true} : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_ex2(%arg0: f32) -> f32 {
    %0 = nvvm.ex2 %arg0 : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_ex2_ftz(%arg0: f32) -> f32 {
    %0 = nvvm.ex2 %arg0 {ftz = true} : f32
    llvm.return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_sin", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg7: f32):
    %7 = "nvvm.sin"(%arg7) <{ftz = false}> : (f32) -> f32
    "llvm.return"(%7) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_sin_ftz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: f32):
    %6 = "nvvm.sin"(%arg6) <{ftz = true}> : (f32) -> f32
    "llvm.return"(%6) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_cos", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: f32):
    %5 = "nvvm.cos"(%arg5) <{ftz = false}> : (f32) -> f32
    "llvm.return"(%5) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_cos_ftz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: f32):
    %4 = "nvvm.cos"(%arg4) <{ftz = true}> : (f32) -> f32
    "llvm.return"(%4) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_lg2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: f32):
    %3 = "nvvm.log2"(%arg3) <{ftz = false}> : (f32) -> f32
    "llvm.return"(%3) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_lg2_ftz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: f32):
    %2 = "nvvm.log2"(%arg2) <{ftz = true}> : (f32) -> f32
    "llvm.return"(%2) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_ex2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: f32):
    %1 = "nvvm.ex2"(%arg1) <{ftz = false}> : (f32) -> f32
    "llvm.return"(%1) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_ex2_ftz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32):
    %0 = "nvvm.ex2"(%arg0) <{ftz = true}> : (f32) -> f32
    "llvm.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
