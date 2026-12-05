#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.global`: declare or define a global memref variable
///
/// The `memref.global` operation declares or defines a named global memref
/// variable. The backing memory for the variable is allocated statically and is
/// described by the type of the variable (which should be a statically shaped
/// memref type). The operation is a declaration if no `initial_value` is
/// specified, else it is a definition. The `initial_value` can either be a unit
/// attribute to represent a definition of an uninitialized global variable, or
/// an elements attribute to represent the definition of a global variable with
/// an initial value. The global variable can also be marked constant using the
/// `constant` unit attribute. Writing to such constant global variables is
/// undefined.
///
/// The global variable can be accessed by using the `memref.get_global` to
/// retrieve the memref for the global variable. Note that the memref
/// for such global variable itself is immutable (i.e., memref.get_global for a
/// given global variable will always return the same memref descriptor).
///
/// Example:
///
/// ```mlir
/// // Private variable with an initial value.
/// memref.global "private" @x : memref<2xf32> = dense<[0.0, 2.0]>
///
/// // Private variable with an initial value and an alignment (power of 2).
/// memref.global "private" @x : memref<2xf32> = dense<[0.0, 2.0]> {alignment = 64}
///
/// // Declaration of an external variable.
/// memref.global "private" @y : memref<4xi32>
///
/// // Uninitialized externally visible variable.
/// memref.global @z : memref<3xf16> = uninitialized
///
/// // Externally visible constant variable.
/// memref.global constant @c : memref<2xi32> = dense<[1, 4]>
/// ```
#[mlir::op(
    "memref.global",
    format = "($sym_visibility^)? (`constant` $constant^)? $sym_name `:` custom<GlobalMemrefOpTypeAndInitialValue>($type, $initial_value) attr-dict",
    ods(
        "sym_name" = C::Str,
        "sym_visibility" = C::Str,
        "constant" = C::Unit
    )
)]
pub struct GlobalOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub sym_visibility: Option<Attribute<'a>>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub initial_value: Option<Attribute<'a>>,
    pub constant: bool,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_accept_0 {
            input: r#"module {
  memref.global @arr : memref<7xf32> = dense<0.0> {acc.declare = #acc.declare<dataClause = acc_create>}
}
"#,
            custom: r#"module {
  memref.global @arr : memref<7xf32> = dense<0.000000e+00> {acc.declare = #acc.declare<dataClause = acc_create>}
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{initial_value = dense<0.000000e+00> : tensor<7xf32>, sym_name = "arr", type = memref<7xf32>}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> ()
}) : () -> ()

"#,
        }
        accept global_accept_1 {
            input: r#"module @rank0_globals {
  memref.global @extern_global : memref<f32>
  memref.global @uninitialized_global : memref<f32> = uninitialized
}
"#,
            custom: r#"module @rank0_globals {
  memref.global @extern_global : memref<f32>
  memref.global @uninitialized_global : memref<f32> = uninitialized
}

"#,
            generic: r#""builtin.module"() <{sym_name = "rank0_globals"}> ({
  "memref.global"() <{sym_name = "extern_global", type = memref<f32>}> : () -> ()
  "memref.global"() <{initial_value, sym_name = "uninitialized_global", type = memref<f32>}> : () -> ()
}) : () -> ()

"#,
        }
        accept global_accept_2 {
            input: r#"memref.global @gscalar : memref<f32> = dense<0.0>

func.func @test_scalar_in_serial() {
  acc.serial {
    %addr = memref.get_global @gscalar : memref<f32>
    %load = memref.load %addr[] : memref<f32>
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  memref.global @gscalar : memref<f32> = dense<0.000000e+00>
  func.func @test_scalar_in_serial() {
    acc.serial {
      %0 = memref.get_global @gscalar : memref<f32>
      %1 = memref.load %0[] : memref<f32>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{initial_value = dense<0.000000e+00> : tensor<f32>, sym_name = "gscalar", type = memref<f32>}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_serial"}> ({
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %0 = "memref.get_global"() <{name = @gscalar}> : () -> memref<f32>
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_cover_0 {
            input: r#"memref.global "private" @gv1 : memref<2xf32>
"#,
            custom: r#"module {
  memref.global "private" @gv1 : memref<2xf32>
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{sym_name = "gv1", sym_visibility = "private", type = memref<2xf32>}> : () -> ()
}) : () -> ()

"#,
        }
        accept global_cover_1 {
            input: r#"memref.global constant @gscalarconst : memref<f32> = dense<1.0>
"#,
            custom: r#"module {
  memref.global constant @gscalarconst : memref<f32> = dense<1.000000e+00>
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{constant, initial_value = dense<1.000000e+00> : tensor<f32>, sym_name = "gscalarconst", type = memref<f32>}> : () -> ()
}) : () -> ()

"#,
        }
        accept global_cover_2 {
            input: r#"memref.global "private" @gv4 : memref<f32> = dense<1.0> {alignment = 64}
"#,
            custom: r#"module {
  memref.global "private" @gv4 : memref<f32> = dense<1.000000e+00> {alignment = 64 : i64}
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{alignment = 64 : i64, initial_value = dense<1.000000e+00> : tensor<f32>, sym_name = "gv4", sym_visibility = "private", type = memref<f32>}> : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for GlobalOp<'a> {}
