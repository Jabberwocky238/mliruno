#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.nocreate`: Represents acc no_create semantics.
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
    "acc.nocreate",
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
pub struct NoCreateOp<'a> {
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
    #[attr(name = "dataClause", dialect = "acc<data_clause", default = "acc_no_create")]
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
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept nocreate_upstream {
            input: r#"func.func @testdataop(%a: memref<f32>, %b: memref<f32>, %c: memref<f32>) -> () {
  %ifCond = arith.constant true
  %1 = acc.present varPtr(%a : memref<f32>) -> memref<f32>
  acc.data dataOperands(%1 : memref<f32>) if(%ifCond) {
  }
  %2 = acc.present varPtr(%a : memref<f32>) -> memref<f32>
  %3 = acc.present varPtr(%b : memref<f32>) -> memref<f32>
  %4 = acc.present varPtr(%c : memref<f32>) -> memref<f32>
  acc.data dataOperands(%2, %3, %4 : memref<f32>, memref<f32>, memref<f32>) {
  }
  %5 = acc.copyin varPtr(%a : memref<f32>) -> memref<f32>
  %6 = acc.copyin varPtr(%b : memref<f32>) -> memref<f32>
  %7 = acc.copyin varPtr(%c : memref<f32>) -> memref<f32>
  acc.data dataOperands(%5, %6, %7 : memref<f32>, memref<f32>, memref<f32>) {
  }
  %8 = acc.copyin varPtr(%a : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
  %9 = acc.copyin varPtr(%b : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
  %10 = acc.copyin varPtr(%c : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
  acc.data dataOperands(%8, %9, %10 : memref<f32>, memref<f32>, memref<f32>) {
  }
  %11 = acc.create varPtr(%a : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
  %12 = acc.create varPtr(%b : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
  %13 = acc.create varPtr(%c : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
  acc.data dataOperands(%11, %12, %13 : memref<f32>, memref<f32>, memref<f32>) {
  }
  %14 = acc.create varPtr(%a : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
  %15 = acc.create varPtr(%b : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
  %16 = acc.create varPtr(%c : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
  acc.data dataOperands(%14, %15, %16 : memref<f32>, memref<f32>, memref<f32>) {
  }
  %20 = acc.create varPtr(%a : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
  %21 = acc.create varPtr(%b : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
  %22 = acc.create varPtr(%c : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
  acc.data dataOperands(%20, %21, %22 : memref<f32>, memref<f32>, memref<f32>) {
  }
  %24 = acc.nocreate varPtr(%b : memref<f32>) -> memref<f32>
  return
}
"#,
            custom: r#"module {
  func.func @testdataop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %true = arith.constant true
    %0 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.data if(%true) dataOperands(%0 : memref<f32>) {
    }
    %1 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    %2 = acc.present varPtr(%arg1 : memref<f32>) -> memref<f32>
    %3 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%1, %2, %3 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %4 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %5 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32>
    %6 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %7 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %8 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %9 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.data dataOperands(%7, %8, %9 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %10 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %11 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %12 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    acc.data dataOperands(%10, %11, %12 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %13 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %14 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %15 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    acc.data dataOperands(%13, %14, %15 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %16 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %17 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %18 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    acc.data dataOperands(%16, %17, %18 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %19 = acc.nocreate varPtr(%arg1 : memref<f32>) -> memref<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%2, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %8 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%8, %9, %10) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %11 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %12 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%11, %12, %13) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %14 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %15 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%14, %15, %16) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %17 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %18 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%17, %18, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %20 = "acc.nocreate"(%arg1) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nocreate_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%2, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %8 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%8, %9, %10) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %11 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %12 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%11, %12, %13) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %14 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %15 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%14, %15, %16) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %17 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %18 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%17, %18, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %20 = "acc.nocreate"(%arg1) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32, name = "x"}> : (memref<f32>) -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testdataop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %true = arith.constant true
    %0 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.data if(%true) dataOperands(%0 : memref<f32>) {
    }
    %1 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    %2 = acc.present varPtr(%arg1 : memref<f32>) -> memref<f32>
    %3 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%1, %2, %3 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %4 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %5 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32>
    %6 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %7 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %8 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %9 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.data dataOperands(%7, %8, %9 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %10 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %11 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %12 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    acc.data dataOperands(%10, %11, %12 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %13 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %14 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %15 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    acc.data dataOperands(%13, %14, %15 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %16 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %17 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %18 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    acc.data dataOperands(%16, %17, %18 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %19 = acc.nocreate varPtr(%arg1 : memref<f32>) -> memref<f32> {name = "x"}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%2, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %8 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%8, %9, %10) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %11 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %12 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%11, %12, %13) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %14 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %15 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%14, %15, %16) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %17 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %18 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%17, %18, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %20 = "acc.nocreate"(%arg1) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "x", operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nocreate_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%2, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %8 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%8, %9, %10) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %11 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %12 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%11, %12, %13) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %14 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %15 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%14, %15, %16) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %17 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %18 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%17, %18, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %20 = "acc.nocreate"(%arg1) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32, recipe = @f}> : (memref<f32>) -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testdataop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %true = arith.constant true
    %0 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.data if(%true) dataOperands(%0 : memref<f32>) {
    }
    %1 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    %2 = acc.present varPtr(%arg1 : memref<f32>) -> memref<f32>
    %3 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%1, %2, %3 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %4 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %5 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32>
    %6 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %7 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %8 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %9 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.data dataOperands(%7, %8, %9 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %10 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %11 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %12 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    acc.data dataOperands(%10, %11, %12 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %13 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %14 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %15 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    acc.data dataOperands(%13, %14, %15 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %16 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %17 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %18 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    acc.data dataOperands(%16, %17, %18 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %19 = acc.nocreate varPtr(%arg1 : memref<f32>) recipe(@f) -> memref<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%2, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %8 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%8, %9, %10) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %11 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %12 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%11, %12, %13) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %14 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %15 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%14, %15, %16) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %17 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %18 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%17, %18, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %20 = "acc.nocreate"(%arg1) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @f, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nocreate_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%2, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %8 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%8, %9, %10) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %11 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %12 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%11, %12, %13) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %14 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %15 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%14, %15, %16) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %17 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %18 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%17, %18, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %20 = "acc.nocreate"(%arg1, %arg0) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testdataop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %true = arith.constant true
    %0 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.data if(%true) dataOperands(%0 : memref<f32>) {
    }
    %1 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    %2 = acc.present varPtr(%arg1 : memref<f32>) -> memref<f32>
    %3 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%1, %2, %3 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %4 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %5 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32>
    %6 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %7 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %8 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %9 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.data dataOperands(%7, %8, %9 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %10 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %11 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %12 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    acc.data dataOperands(%10, %11, %12 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %13 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %14 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %15 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    acc.data dataOperands(%13, %14, %15 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %16 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %17 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %18 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    acc.data dataOperands(%16, %17, %18 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %19 = acc.nocreate varPtr(%arg1 : memref<f32>) varPtrPtr(%arg0 : memref<f32>) -> memref<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%2, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %8 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%8, %9, %10) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %11 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %12 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%11, %12, %13) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %14 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %15 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%14, %15, %16) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %17 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %18 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%17, %18, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %20 = "acc.nocreate"(%arg1, %arg0) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify nocreate_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%2, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %8 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%8, %9, %10) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %11 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %12 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%11, %12, %13) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %14 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %15 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%14, %15, %16) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %17 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %18 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%17, %18, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %20 = "acc.nocreate"(%arg1, %arg0) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 1>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.nocreate' op operand #1 must be variadic of integer or index, but got 'memref<f32>'"#,
        }
        reject_verify nocreate_cover_6 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%2, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %8 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%8, %9, %10) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %11 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %12 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%11, %12, %13) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %14 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %15 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%14, %15, %16) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %17 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %18 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%17, %18, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %20 = "acc.nocreate"(%arg1, %arg0) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.nocreate' op operand #1 must be variadic of Type for representing acc data clause bounds information, but got 'memref<f32>'"#,
        }
        accept nocreate_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%2, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %8 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%8, %9, %10) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %11 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %12 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%11, %12, %13) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %14 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %15 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%14, %15, %16) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %17 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %18 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%17, %18, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %20 = "acc.nocreate"(%arg1) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32, asyncOnly = []}> : (memref<f32>) -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testdataop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %true = arith.constant true
    %0 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.data if(%true) dataOperands(%0 : memref<f32>) {
    }
    %1 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    %2 = acc.present varPtr(%arg1 : memref<f32>) -> memref<f32>
    %3 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%1, %2, %3 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %4 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %5 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32>
    %6 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %7 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %8 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %9 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.data dataOperands(%7, %8, %9 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %10 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %11 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %12 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    acc.data dataOperands(%10, %11, %12 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %13 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %14 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %15 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    acc.data dataOperands(%13, %14, %15 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %16 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %17 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %18 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    acc.data dataOperands(%16, %17, %18 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %19 = acc.nocreate varPtr(%arg1 : memref<f32>) async() -> memref<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%2, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %8 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%8, %9, %10) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %11 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %12 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%11, %12, %13) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %14 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %15 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%14, %15, %16) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %17 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %18 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%17, %18, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %20 = "acc.nocreate"(%arg1) <{asyncOnly = [], dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nocreate_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%2, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %8 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%8, %9, %10) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %11 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %12 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%11, %12, %13) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %14 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %15 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%14, %15, %16) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %17 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %18 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%17, %18, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %20 = "acc.nocreate"(%arg1) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32, asyncOperandsDeviceType = []}> : (memref<f32>) -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testdataop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %true = arith.constant true
    %0 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.data if(%true) dataOperands(%0 : memref<f32>) {
    }
    %1 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    %2 = acc.present varPtr(%arg1 : memref<f32>) -> memref<f32>
    %3 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%1, %2, %3 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %4 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %5 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32>
    %6 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %7 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %8 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %9 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.data dataOperands(%7, %8, %9 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %10 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %11 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %12 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    acc.data dataOperands(%10, %11, %12 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %13 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %14 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %15 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    acc.data dataOperands(%13, %14, %15 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %16 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %17 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %18 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    acc.data dataOperands(%16, %17, %18 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %19 = acc.nocreate varPtr(%arg1 : memref<f32>) async() -> memref<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%2, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %8 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%8, %9, %10) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %11 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %12 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%11, %12, %13) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %14 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %15 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%14, %15, %16) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %17 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %18 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%17, %18, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %20 = "acc.nocreate"(%arg1) <{asyncOperandsDeviceType = [], dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
