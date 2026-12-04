#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.declare_simd`: declare simd directive
///
/// "omp.declare_simd" models the OpenMP `declare simd` directive.
///
/// This is a declarative operation (no region) intended to appear inside
/// a function body. It attaches clauses of declare simd to the enclosing
/// function.
///
/// Example:
/// ```mlir
/// func.func @add(%a: memref<16xi32>) {
///   omp.declare_simd simdlen(8) aligned(%a : memref<16xi32> -> 64 : i64)
///   ...
/// }
/// ```
///
/// The `alignments` attribute additionally specifies alignment of each
/// corresponding aligned operand. Note that `aligned_vars` and `alignments`
/// must contain the same number of elements.
///
/// The `inbranch` clause indicates that the generated SIMD function variant
/// is intended for use in conditional branches.
///
/// The `linear_step_vars` operand additionally specifies the step for each
/// associated linear operand. Note that the `linear_vars` and
/// `linear_step_vars` variadic lists should contain the same number of
/// elements.
///
/// The `linear_modifiers` attribute optionally specifies a per-variable
/// linear-modifier: `val`, `ref`, or `uval`. When omitted, the default
/// modifier is determined by the language semantics.
///
/// The `notinbranch` clause indicates that the generated SIMD function variant
/// is intended for use when not in conditional branches.
///
/// When a `simdlen` clause is present, the preferred number of iterations to be
/// executed concurrently is the value provided to the `simdlen` clause.
///
/// The `uniform` clause declares one or more arguments to have an invariant
/// value for all concurrent invocations of the function in the execution of
/// a single SIMD loop.
///
#[mlir::op(
    "omp.declare_simd",
    format = "oilist(`aligned` `(` custom<AlignedClause>($aligned_vars, type($aligned_vars), $alignments) `)` | `inbranch` $inbranch | `linear` `(` custom<LinearClause>($linear_vars, type($linear_vars), $linear_step_vars, type($linear_step_vars), $linear_modifiers) `)` | `notinbranch` $notinbranch | `simdlen` `(` $simdlen `)` | `uniform` `(` custom<UniformClause>($uniform_vars, type($uniform_vars)) `)`) attr-dict",
    traits(AttrSizedOperandSegments),
    ods(
        "inbranch" = C::Unit,
        "notinbranch" = C::Unit,
        "simdlen" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: Some(1),
            cases: None
        }
    ),
    types(
        "aligned_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "linear_vars" = Tp::Not(&Tp::Token),
        "linear_step_vars" = Tp::Int(
            None,
            None
        ),
        "uniform_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ])
    )
)]
pub struct DeclareSimdOp<'a> {
    #[slot(aligned_vars_ty)]
    pub aligned_vars: Vec<ValueId>,
    #[slot(linear_vars_ty)]
    pub linear_vars: Vec<ValueId>,
    #[slot(linear_step_vars_ty)]
    pub linear_step_vars: Vec<ValueId>,
    #[slot(uniform_vars_ty)]
    pub uniform_vars: Vec<ValueId>,
    pub alignments: Option<Attribute<'a>>,
    pub inbranch: bool,
    pub linear_var_types: Option<Attribute<'a>>,
    pub linear_modifiers: Option<Attribute<'a>>,
    pub notinbranch: bool,
    #[attr(int = "i64")]
    pub simdlen: Option<Attribute<'a>>,
    pub aligned_vars_ty: Vec<Type<'a>>,
    pub linear_vars_ty: Vec<Type<'a>>,
    pub linear_step_vars_ty: Vec<Type<'a>>,
    pub uniform_vars_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept declare_simd_upstream {
            input: r#"func.func @omp_declare_simd() -> () {
  omp.declare_simd
  return
}
"#,
            custom: r#"module {
  func.func @omp_declare_simd() {
    omp.declare_simd
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "omp_declare_simd"}> ({
    "omp.declare_simd"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_simd_cover_0 {
            input: r#"func.func @omp_declare_simd_inbranch() -> () {
  omp.declare_simd inbranch
  return
}
"#,
            custom: r#"module {
  func.func @omp_declare_simd_inbranch() {
    omp.declare_simd inbranch
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "omp_declare_simd_inbranch"}> ({
    "omp.declare_simd"() <{inbranch, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_simd_cover_1 {
            input: r#"func.func @omp_declare_simd_simdlen() -> () {
  omp.declare_simd simdlen(8)
  return
}
"#,
            custom: r#"module {
  func.func @omp_declare_simd_simdlen() {
    omp.declare_simd simdlen(8)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "omp_declare_simd_simdlen"}> ({
    "omp.declare_simd"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, simdlen = 8 : i64}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_simd_cover_2 {
            input: r#"func.func @omp_declare_simd_notinbranch() -> () {
  omp.declare_simd notinbranch
  return
}
"#,
            custom: r#"module {
  func.func @omp_declare_simd_notinbranch() {
    omp.declare_simd notinbranch
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "omp_declare_simd_notinbranch"}> ({
    "omp.declare_simd"() <{notinbranch, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_simd_cover_3 {
            input: r#"func.func @omp_declare_simd_linear_val(%iv: i32, %step: i32) -> () {
  omp.declare_simd linear(val(%iv : i32 = %step : i32))
  return
}
"#,
            custom: r#"module {
  func.func @omp_declare_simd_linear_val(%arg0: i32, %arg1: i32) {
    omp.declare_simd linear(val(%arg0 : i32 = %arg1 : i32))
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "omp_declare_simd_linear_val"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    "omp.declare_simd"(%arg0, %arg1) <{linear_modifiers = [#omp<linear_modifier(val)>], operandSegmentSizes = array<i32: 0, 1, 1, 0>}> : (i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_simd_cover_4 {
            input: r#"func.func @omp_declare_simd_uniform(%a: f64, %b: f64,
                                    %p0: memref<i32>, %p1: memref<i32>) -> () {
  omp.declare_simd uniform(%p0 : memref<i32>, %p1 : memref<i32>)
  return
}
"#,
            custom: r#"module {
  func.func @omp_declare_simd_uniform(%arg0: f64, %arg1: f64, %arg2: memref<i32>, %arg3: memref<i32>) {
    omp.declare_simd uniform(%arg2 : memref<i32>, %arg3 : memref<i32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, f64, memref<i32>, memref<i32>) -> (), sym_name = "omp_declare_simd_uniform"}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: memref<i32>, %arg3: memref<i32>):
    "omp.declare_simd"(%arg2, %arg3) <{operandSegmentSizes = array<i32: 0, 0, 0, 2>}> : (memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_simd_cover_5 {
            input: r#"func.func @omp_declare_simd_aligned(%a: f64, %b: f64,
                                         %p0: memref<i32>, %p1: memref<i32>) -> () {
  omp.declare_simd aligned(%p0 : memref<i32> -> 32 : i64,
                           %p1 : memref<i32> -> 128 : i64)

  return
}
"#,
            custom: r#"module {
  func.func @omp_declare_simd_aligned(%arg0: f64, %arg1: f64, %arg2: memref<i32>, %arg3: memref<i32>) {
    omp.declare_simd aligned(%arg2 : memref<i32> -> 32 : i64, %arg3 : memref<i32> -> 128 : i64)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, f64, memref<i32>, memref<i32>) -> (), sym_name = "omp_declare_simd_aligned"}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: memref<i32>, %arg3: memref<i32>):
    "omp.declare_simd"(%arg2, %arg3) <{alignments = [32, 128], operandSegmentSizes = array<i32: 2, 0, 0, 0>}> : (memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_simd_cover_6 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "omp_declare_simd"}> ({
    "omp.declare_simd"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, linear_var_types = []}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_declare_simd() {
    omp.declare_simd {linear_var_types = []}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "omp_declare_simd"}> ({
    "omp.declare_simd"() <{linear_var_types = [], operandSegmentSizes = array<i32: 0, 0, 0, 0>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
