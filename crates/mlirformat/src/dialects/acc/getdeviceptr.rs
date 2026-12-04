#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.getdeviceptr`: Gets device address if variable exists on device.
///
/// This operation is used to get the `accPtr` for a variable. This is often
///   used in conjunction with data exit operations when the data entry
///   operation is not visible. This operation can have a `dataClause` argument
///   that is any of the valid `mlir::acc::DataClause` entries.
///   \
///
/// Description of arguments:
/// - `var`: The variable to copy. Must be either `MappableType` or
/// `PointerLikeType`.
/// - `varType`: The type of the variable that is being copied. When `var` is
/// a `MappableType`, this matches the type of `var`. When `var` is a
/// `PointerLikeType`, this type holds information about the target of the
/// pointer.
/// - `varPtrPtr`: Specifies the address of the address of `var` - only used
/// when the variable copied is a field in a struct. This is important for
/// OpenACC due to implicit attach semantics on data clauses (2.6.4).
/// - `bounds`: Used when copying just slice of array or array's bounds are not
/// encoded in type. They are in rank order where rank 0 is inner-most dimension.
/// - `asyncOperands` and `asyncOperandsDeviceType`:
/// pair-wise lists of the async clause values associated with device_type's.
/// - `asyncOnly`: a list of device_type's for which async clause
/// does not specify a value (default is acc_async_noval - OpenACC 3.3 2.16.1).
/// - `dataClause`: Keeps track of the data clause the user used. This is because
/// the acc operations are decomposed. So a 'copy' clause is decomposed to both
/// `acc.copyin` and `acc.copyout` operations, but both have dataClause that
/// specifies `acc_copy` in this field.
/// - `structured`: Flag to note whether this is associated with structured region
/// (parallel, kernels, data) or unstructured (enter data, exit data). This is
/// important due to spec specifically calling out structured and dynamic reference
/// counters (2.6.7).
/// - `implicit`: Whether this is an implicitly generated operation, such as copies
/// done to satisfy "Variables with Implicitly Determined Data Attributes" in 2.6.2.
/// - `modifiers`: Keeps track of the data clause modifiers (eg zero, readonly, etc)
/// - `name`: Holds the name of variable as specified in user clause (including bounds).
///
/// The async values attached to the data entry operation imply that the data
/// action applies to all device types specified by the device_type clauses
/// using the activity queues on these devices as defined by the async values.
#[mlir::op(
    "acc.getdeviceptr",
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
pub struct GetDevicePtrOp<'a> {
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
    #[attr(name = "dataClause", dialect = "acc<data_clause", default = "acc_getdeviceptr")]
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
        accept getdeviceptr_accept_0 {
            input: r#"func.func @test_getdeviceptr_opaque_ptr(%a: !llvm.ptr) -> () {
  %0 = acc.getdeviceptr varPtr(%a : !llvm.ptr) -> !llvm.ptr
  acc.declare_enter dataOperands(%0 : !llvm.ptr)
  return
}
"#,
            custom: r#"module {
  func.func @test_getdeviceptr_opaque_ptr(%arg0: !llvm.ptr) {
    %0 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) -> !llvm.ptr
    %1 = acc.declare_enter dataOperands(%0 : !llvm.ptr)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.ptr}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"(%0) : (!llvm.ptr) -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept getdeviceptr_accept_1 {
            input: r#"func.func @testexitdataop(%a: memref<f32>, %ifCond: i1) -> () {
  %0 = acc.getdeviceptr varPtr(%a : memref<f32>) -> memref<f32>
  acc.exit_data if(%ifCond) dataOperands(%0 : memref<f32>)
  acc.delete accPtr(%0 : memref<f32>)
  return
}
"#,
            custom: r#"module {
  func.func @testexitdataop(%arg0: memref<f32>, %arg1: i1) {
    %0 = acc.getdeviceptr varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.exit_data if(%arg1) dataOperands(%0 : memref<f32>)
    acc.delete accPtr(%0 : memref<f32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, i1) -> (), sym_name = "testexitdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: i1):
    %0 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.exit_data"(%arg1, %0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept getdeviceptr_accept_2 {
            input: r#"func.func @exit_data_true(%d1 : memref<f32>) {
  %true = arith.constant true
  %0 = acc.getdeviceptr varPtr(%d1 : memref<f32>) -> memref<f32>
  acc.exit_data async if(%true) dataOperands(%0 : memref<f32>)
  acc.delete accPtr(%0 : memref<f32>)
  return
}
"#,
            custom: r#"module {
  func.func @exit_data_true(%arg0: memref<f32>) {
    %true = arith.constant true
    %0 = acc.getdeviceptr varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.exit_data if(%true) async dataOperands(%0 : memref<f32>)
    acc.delete accPtr(%0 : memref<f32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> (), sym_name = "exit_data_true"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.exit_data"(%0, %1) <{async, operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept getdeviceptr_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.ptr, name = "x"}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"(%0) : (!llvm.ptr) -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_getdeviceptr_opaque_ptr(%arg0: !llvm.ptr) {
    %0 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) -> !llvm.ptr {name = "x"}
    %1 = acc.declare_enter dataOperands(%0 : !llvm.ptr)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "x", operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.ptr}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"(%0) : (!llvm.ptr) -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept getdeviceptr_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.ptr, recipe = @f}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"(%0) : (!llvm.ptr) -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_getdeviceptr_opaque_ptr(%arg0: !llvm.ptr) {
    %0 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) recipe(@f) -> !llvm.ptr
    %1 = acc.declare_enter dataOperands(%0 : !llvm.ptr)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @f, structured = true, varType = !llvm.ptr}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"(%0) : (!llvm.ptr) -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept getdeviceptr_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = !llvm.ptr}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"(%0) : (!llvm.ptr) -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_getdeviceptr_opaque_ptr(%arg0: !llvm.ptr) {
    %0 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varPtrPtr(%arg0 : !llvm.ptr) -> !llvm.ptr
    %1 = acc.declare_enter dataOperands(%0 : !llvm.ptr)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = !llvm.ptr}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"(%0) : (!llvm.ptr) -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify getdeviceptr_cover_6 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = !llvm.ptr}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"(%0) : (!llvm.ptr) -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.getdeviceptr' op operand #1 must be variadic of Type for representing acc data clause bounds information, but got '!llvm.ptr'"#,
        }
        accept getdeviceptr_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.ptr, asyncOnly = []}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"(%0) : (!llvm.ptr) -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_getdeviceptr_opaque_ptr(%arg0: !llvm.ptr) {
    %0 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) async() -> !llvm.ptr
    %1 = acc.declare_enter dataOperands(%0 : !llvm.ptr)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0) <{asyncOnly = [], dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.ptr}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"(%0) : (!llvm.ptr) -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept getdeviceptr_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.ptr, asyncOperandsDeviceType = []}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"(%0) : (!llvm.ptr) -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_getdeviceptr_opaque_ptr(%arg0: !llvm.ptr) {
    %0 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) async() -> !llvm.ptr
    %1 = acc.declare_enter dataOperands(%0 : !llvm.ptr)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "test_getdeviceptr_opaque_ptr"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.getdeviceptr"(%arg0) <{asyncOperandsDeviceType = [], dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.ptr}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "acc.declare_enter"(%0) : (!llvm.ptr) -> !acc.declare_token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept getdeviceptr_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, i1) -> (), sym_name = "testexitdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: i1):
    %0 = "acc.getdeviceptr"(%arg0, %arg1) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 1>, structured = true, varType = f32}> : (memref<f32>, i1) -> memref<f32>
    "acc.exit_data"(%arg1, %0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testexitdataop(%arg0: memref<f32>, %arg1: i1) {
    %0 = acc.getdeviceptr varPtr(%arg0 : memref<f32>) async() -> memref<f32>
    acc.exit_data if(%arg1) dataOperands(%0 : memref<f32>)
    acc.delete accPtr(%0 : memref<f32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, i1) -> (), sym_name = "testexitdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: i1):
    %0 = "acc.getdeviceptr"(%arg0, %arg1) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 1>, structured = true, varType = f32}> : (memref<f32>, i1) -> memref<f32>
    "acc.exit_data"(%arg1, %0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
