#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from gpu.gen.rs ----

/// `gpu.all_reduce`: Reduce values among workgroup.
///
/// The `all_reduce` op reduces the value of every work item across a local
/// workgroup. The result is equal for all work items of a workgroup.
///
/// For example, both
///
/// ```mlir
/// %1 = gpu.all_reduce add %0 {} : (f32) -> (f32)
/// %2 = gpu.all_reduce %0 {
/// ^bb(%lhs : f32, %rhs : f32):
///   %sum = arith.addf %lhs, %rhs : f32
///   "gpu.yield"(%sum) : (f32) -> ()
/// } : (f32) -> (f32)
/// ```
///
/// compute the sum of each work item's %0 value. The first version specifies
/// the accumulation as operation, whereas the second version specifies the
/// accumulation as code region. The reduction operation must be one of:
/// *  Integer types: `add`, `mul`, `minui`, `minsi`, `maxui`, `maxsi`, `and`,
///    `or`, `xor`
/// *  Floating point types: `add`, `mul`, `minnumf`, `maxnumf`, `minimumf`,
///    `maximumf`
///
/// If `uniform` flag is set either none or all work items of a workgroup
/// need to execute this op in convergence.
#[mlir::op(
    "gpu.all_reduce",
    format = "custom<AllReduceOperation>($op) $value (`uniform` $uniform^)? $body attr-dict `:` functional-type($value, $result)",
    results(result),
    traits(
        IsIsolatedFromAbove,
        SameOperandsAndResultType
    ),
    ods(
        "op" = C::DialectCases(
            "gpu.all_reduce_op",
            Pick::OneOf(&[
                "add",
                "mul",
                "minui",
                "minsi",
                "minnumf",
                "maxui",
                "maxsi",
                "maxnumf",
                "and",
                "or",
                "xor",
                "minimumf",
                "maximumf"
            ])
        ),
        "uniform" = C::Unit
    ),
    types(
        "value" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat
        ])
    )
)]
pub struct AllReduceOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[attr(dialect = "gpu<all_reduce_op")]
    pub op: Option<Attribute<'a>>,
    pub uniform: bool,
    pub body: RegionId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept all_reduce_accept_0 {
            input: r#"gpu.module @kernels {

  gpu.func @kernel(%arg0 : f32) kernel {
    %sum = gpu.all_reduce add %arg0 uniform {} : (f32) -> (f32)
    gpu.return
  }

}
"#,
            custom: r#"module {
  gpu.module @kernels {
    gpu.func @kernel(%arg0: f32) kernel {
      %0 = gpu.all_reduce add %arg0 uniform {
      } : (f32) -> f32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (f32) -> (), kernel}> ({
    ^bb0(%arg0: f32):
      %0 = "gpu.all_reduce"(%arg0) <{op = #gpu<all_reduce_op add>, uniform}> ({
      }) : (f32) -> f32
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept all_reduce_accept_1 {
            input: r#"gpu.module @kernels {

  gpu.func @kernel(%arg0 : f32) kernel {
    %sum = gpu.all_reduce maxnumf %arg0 uniform {} : (f32) -> (f32)
    gpu.return
  }

}
"#,
            custom: r#"module {
  gpu.module @kernels {
    gpu.func @kernel(%arg0: f32) kernel {
      %0 = gpu.all_reduce maxnumf %arg0 uniform {
      } : (f32) -> f32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (f32) -> (), kernel}> ({
    ^bb0(%arg0: f32):
      %0 = "gpu.all_reduce"(%arg0) <{op = #gpu<all_reduce_op maxnumf>, uniform}> ({
      }) : (f32) -> f32
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept all_reduce_accept_2 {
            input: r#"gpu.module @test_module {
  gpu.func @gpu_all_reduce_op() {
    %arg0 = arith.constant 1.0 : f32
    %result = gpu.all_reduce add %arg0 uniform {} : (f32) -> (f32)

    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    gpu.func @gpu_all_reduce_op() {
      %cst = arith.constant 1.000000e+00 : f32
      %0 = gpu.all_reduce add %cst uniform {
      } : (f32) -> f32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %1 = "gpu.all_reduce"(%0) <{op = #gpu<all_reduce_op add>, uniform}> ({
      }) : (f32) -> f32
      "gpu.return"() : () -> ()
    }) {sym_name = "gpu_all_reduce_op"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept all_reduce_cover_0 {
            input: r#"gpu.module @test_module_3 {
  gpu.func @gpu_all_reduce_region() {
    %arg0 = arith.constant 1 : i32
    %result = gpu.all_reduce %arg0 uniform {
    ^bb(%lhs : i32, %rhs : i32):
      %xor = arith.xori %lhs, %rhs : i32
      "gpu.yield"(%xor) : (i32) -> ()
    } : (i32) -> (i32)
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module_3 {
    gpu.func @gpu_all_reduce_region() {
      %c1_i32 = arith.constant 1 : i32
      %0 = gpu.all_reduce  %c1_i32 uniform {
      ^bb0(%arg0: i32, %arg1: i32):
        %1 = arith.xori %arg0, %arg1 : i32
        gpu.yield %1 : i32
      } : (i32) -> i32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module_3"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %1 = "gpu.all_reduce"(%0) <{uniform}> ({
      ^bb0(%arg0: i32, %arg1: i32):
        %2 = "arith.xori"(%arg0, %arg1) : (i32, i32) -> i32
        "gpu.yield"(%2) : (i32) -> ()
      }) : (i32) -> i32
      "gpu.return"() : () -> ()
    }) {sym_name = "gpu_all_reduce_region"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept all_reduce_cover_1 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Kernel, Addresses, Groups, GroupNonUniformArithmetic, GroupUniformArithmeticKHR], []>, #spirv.resource_limits<>>
} {

gpu.module @kernels {
  gpu.func @test(%arg : f32) kernel
    attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
    %reduced = gpu.all_reduce add %arg {} : (f32) -> (f32)
    gpu.return
  }
}

}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Kernel, Addresses, Groups, GroupNonUniformArithmetic, GroupUniformArithmeticKHR], []>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @test(%arg0: f32) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.all_reduce add %arg0 {
      } : (f32) -> f32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (f32) -> (), kernel}> ({
    ^bb0(%arg0: f32):
      %0 = "gpu.all_reduce"(%arg0) <{op = #gpu<all_reduce_op add>}> ({
      }) : (f32) -> f32
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "test"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Kernel, Addresses, Groups, GroupNonUniformArithmetic, GroupUniformArithmeticKHR], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
    }
}
