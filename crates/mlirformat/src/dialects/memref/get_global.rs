#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.get_global`: get the memref pointing to a global variable
///
/// The `memref.get_global` operation retrieves the memref pointing to a
/// named global variable. If the global variable is marked constant, writing
/// to the result memref (such as through a `memref.store` operation) is
/// undefined.
///
/// Example:
///
/// ```mlir
/// %x = memref.get_global @foo : memref<2xf32>
/// ```
#[mlir::op(
    "memref.get_global",
    format = "$name `:` type($result) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("name" = C::FlatSymbolRef),
    kinds(results = [K::MemRef]),
    types("result" = Tp::And(&[
        Tp::MemRef,
        Tp::Elem(&Tp::Not(&Tp::Token)),
        Tp::StaticShape
    ]))
)]
pub struct GetGlobalOp<'a> {
    pub name: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_global_accept_0 {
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
        accept get_global_accept_1 {
            input: r#"memref.global constant @gscalarconst : memref<f32> = dense<1.0>

func.func @test_constant_in_serial() {
  acc.serial {
    %addr = memref.get_global @gscalarconst : memref<f32>
    %load = memref.load %addr[] : memref<f32>
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  memref.global constant @gscalarconst : memref<f32> = dense<1.000000e+00>
  func.func @test_constant_in_serial() {
    acc.serial {
      %0 = memref.get_global @gscalarconst : memref<f32>
      %1 = memref.load %0[] : memref<f32>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{constant, initial_value = dense<1.000000e+00> : tensor<f32>, sym_name = "gscalarconst", type = memref<f32>}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_constant_in_serial"}> ({
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %0 = "memref.get_global"() <{name = @gscalarconst}> : () -> memref<f32>
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept get_global_accept_2 {
            input: r#"memref.global "private" constant @__constant_4xf32 : memref<4xf32> = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]>

func.func @op_without_aliasing_and_allocation() -> memref<4xf32> {
  %0 = memref.get_global @__constant_4xf32 : memref<4xf32>
  return %0 : memref<4xf32>
}
"#,
            custom: r#"module {
  memref.global "private" constant @__constant_4xf32 : memref<4xf32> = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]>
  func.func @op_without_aliasing_and_allocation() -> memref<4xf32> {
    %0 = memref.get_global @__constant_4xf32 : memref<4xf32>
    return %0 : memref<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{constant, initial_value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : tensor<4xf32>, sym_name = "__constant_4xf32", sym_visibility = "private", type = memref<4xf32>}> : () -> ()
  "func.func"() <{function_type = () -> memref<4xf32>, sym_name = "op_without_aliasing_and_allocation"}> ({
    %0 = "memref.get_global"() <{name = @__constant_4xf32}> : () -> memref<4xf32>
    "func.return"(%0) : (memref<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
