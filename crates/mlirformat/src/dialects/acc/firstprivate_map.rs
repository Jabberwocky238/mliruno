#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.firstprivate_map`: Represents the mapping of the initial value for firstprivate semantics.
///
/// The `acc.firstprivate_map` operation is an intermediate representation
/// used during the decomposition of `acc.firstprivate` operations. It
/// represents the mapping of the initial value from the host to the device,
/// which is then used to initialize per-thread private copies.
///
/// This operation is distinct from `acc.copyin` because:
/// - `acc.copyin` includes present counter updates, but private variables
///   do not impact reference counters
/// - The mapped value is used to initialize private copies rather than
///   being accessed directly
#[mlir::op(
    "acc.firstprivate_map",
    format = "custom<Var>($var) `:` custom<VarPtrType>(type($var), $varType) oilist(`varPtrPtr` `(` $varPtrPtr `:` type($varPtrPtr) `)` | `bounds` `(` $bounds `)` | `async` `` custom<DeviceTypeOperandsWithKeywordOnly>($asyncOperands, type($asyncOperands), $asyncOperandsDeviceType, $asyncOnly) | `recipe` `(` custom<RecipeSym>($recipe) `)`) `->` type($accVar) attr-dict",
    results(acc_var),
    traits(AttrSizedOperandSegments),
    effects(custom),
    ods(
        "varType" = C::Type(None),
        "dataClause" = C::DialectCases(
            "acc.data_clause",
            Pick::OneOf(&[
                "acc_copyin",
                "acc_copyin_readonly",
                "acc_copy",
                "acc_copyout",
                "acc_copyout_zero",
                "acc_present",
                "acc_create",
                "acc_create_zero",
                "acc_delete",
                "acc_attach",
                "acc_detach",
                "acc_no_create",
                "acc_private",
                "acc_firstprivate",
                "acc_deviceptr",
                "acc_getdeviceptr",
                "acc_update_host",
                "acc_update_self",
                "acc_update_device",
                "acc_use_device",
                "acc_reduction",
                "acc_declare_device_resident",
                "acc_declare_link",
                "acc_cache",
                "acc_cache_readonly"
            ])
        ),
        "structured" = C::Bool,
        "implicit" = C::Bool,
        "modifiers" = C::Dialect("acc.data_clause_modifier"),
        "name" = C::Str,
        "recipe" = C::SymbolRef
    ),
    types(
        "bounds" = Tp::Dialect("acc.data_bounds_ty"),
        "asyncOperands" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ])
    )
)]
pub struct FirstprivateMapInitialOp<'a> {
    #[slot(var_ty)]
    pub var: ValueId,
    #[slot(var_ptr_ptr_ty, name = "varPtrPtr")]
    pub var_ptr_ptr: Vec<ValueId>,
    #[slot(bounds_ty)]
    pub bounds: Vec<ValueId>,
    #[slot(async_operands_ty, name = "asyncOperands")]
    pub async_operands: Vec<ValueId>,
    #[attr(name = "varType")]
    pub var_type: Attribute<'a>,
    #[attr(name = "asyncOperandsDeviceType")]
    pub async_operands_device_type: Option<Attribute<'a>>,
    #[attr(name = "asyncOnly")]
    pub async_only: Option<Attribute<'a>>,
    #[attr(name = "dataClause", dialect = "acc<data_clause", default = "acc_firstprivate")]
    pub data_clause: Option<Attribute<'a>>,
    #[attr(default = "true")]
    pub structured: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub implicit: Option<Attribute<'a>>,
    #[attr(dialect = "acc<data_clause_modifier", default = "none")]
    pub modifiers: Option<Attribute<'a>>,
    pub name: Option<Attribute<'a>>,
    pub recipe: Option<Attribute<'a>>,
    pub var_ty: Type<'a>,
    pub var_ptr_ptr_ty: Vec<Type<'a>>,
    #[dtype(is = "!acc.data_bounds_ty")]
    pub bounds_ty: Type<'a>,
    pub async_operands_ty: Vec<Type<'a>>,
    #[dtype(name = "accVar")]
    pub acc_var: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept firstprivate_map_accept_0 {
            input: r#"func.func @test_firstprivate_map(%arg0: memref<10xf32>) {
  %mapped = acc.firstprivate_map varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>

  acc.parallel {
    %local = memref.alloca() : memref<10xf32>

    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %c1 = arith.constant 1 : index

    scf.for %i = %c0 to %c10 step %c1 {
      %val = memref.load %mapped[%i] : memref<10xf32>
      memref.store %val, %local[%i] : memref<10xf32>
    }

    acc.yield
  }

  return
}
"#,
            custom: r#"module {
  func.func @test_firstprivate_map(%arg0: memref<10xf32>) {
    %0 = acc.firstprivate_map varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.parallel {
      %alloca = memref.alloca() : memref<10xf32>
      %c0 = arith.constant 0 : index
      %c10 = arith.constant 10 : index
      %c1 = arith.constant 1 : index
      scf.for %arg1 = %c0 to %c10 step %c1 {
        %1 = memref.load %0[%arg1] : memref<10xf32>
        memref.store %1, %alloca[%arg1] : memref<10xf32>
      }
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept firstprivate_map_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>, name = "x"}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_firstprivate_map(%arg0: memref<10xf32>) {
    %0 = acc.firstprivate_map varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {name = "x"}
    acc.parallel {
      %alloca = memref.alloca() : memref<10xf32>
      %c0 = arith.constant 0 : index
      %c10 = arith.constant 10 : index
      %c1 = arith.constant 1 : index
      scf.for %arg1 = %c0 to %c10 step %c1 {
        %1 = memref.load %0[%arg1] : memref<10xf32>
        memref.store %1, %alloca[%arg1] : memref<10xf32>
      }
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "x", operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept firstprivate_map_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>, recipe = @f}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_firstprivate_map(%arg0: memref<10xf32>) {
    %0 = acc.firstprivate_map varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) recipe(@f) -> memref<10xf32>
    acc.parallel {
      %alloca = memref.alloca() : memref<10xf32>
      %c0 = arith.constant 0 : index
      %c10 = arith.constant 10 : index
      %c1 = arith.constant 1 : index
      scf.for %arg1 = %c0 to %c10 step %c1 {
        %1 = memref.load %0[%arg1] : memref<10xf32>
        memref.store %1, %alloca[%arg1] : memref<10xf32>
      }
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @f, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept firstprivate_map_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_firstprivate_map(%arg0: memref<10xf32>) {
    %0 = acc.firstprivate_map varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) varPtrPtr(%arg0 : memref<10xf32>) -> memref<10xf32>
    acc.parallel {
      %alloca = memref.alloca() : memref<10xf32>
      %c0 = arith.constant 0 : index
      %c10 = arith.constant 10 : index
      %c1 = arith.constant 1 : index
      scf.for %arg1 = %c0 to %c10 step %c1 {
        %1 = memref.load %0[%arg1] : memref<10xf32>
        memref.store %1, %alloca[%arg1] : memref<10xf32>
      }
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify firstprivate_map_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 1>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.firstprivate_map' op operand #1 must be variadic of integer or index, but got 'memref<10xf32>'"#,
        }
        reject_verify firstprivate_map_cover_6 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.firstprivate_map' op operand #1 must be variadic of Type for representing acc data clause bounds information, but got 'memref<10xf32>'"#,
        }
        accept firstprivate_map_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>, asyncOnly = []}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_firstprivate_map(%arg0: memref<10xf32>) {
    %0 = acc.firstprivate_map varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) async() -> memref<10xf32>
    acc.parallel {
      %alloca = memref.alloca() : memref<10xf32>
      %c0 = arith.constant 0 : index
      %c10 = arith.constant 10 : index
      %c1 = arith.constant 1 : index
      scf.for %arg1 = %c0 to %c10 step %c1 {
        %1 = memref.load %0[%arg1] : memref<10xf32>
        memref.store %1, %alloca[%arg1] : memref<10xf32>
      }
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0) <{asyncOnly = [], dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept firstprivate_map_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>, asyncOperandsDeviceType = []}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_firstprivate_map(%arg0: memref<10xf32>) {
    %0 = acc.firstprivate_map varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) async() -> memref<10xf32>
    acc.parallel {
      %alloca = memref.alloca() : memref<10xf32>
      %c0 = arith.constant 0 : index
      %c10 = arith.constant 10 : index
      %c1 = arith.constant 1 : index
      scf.for %arg1 = %c0 to %c10 step %c1 {
        %1 = memref.load %0[%arg1] : memref<10xf32>
        memref.store %1, %alloca[%arg1] : memref<10xf32>
      }
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0) <{asyncOperandsDeviceType = [], dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
