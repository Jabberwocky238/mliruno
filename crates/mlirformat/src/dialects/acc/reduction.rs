#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.reduction`: Represents reduction semantics for acc reduction clause.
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
    "acc.reduction",
    verifier,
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
pub struct ReductionOp<'a> {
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
    #[attr(name = "dataClause", dialect = "acc<data_clause", default = "acc_reduction")]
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

impl<'a> crate::VerifyOp<'a> for ReductionOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            // `checkRecipe` (no type upstream is a `MappableType`, which would need none)
            let Some(r) = crate::Op::prop(self, "recipe") else { return Err("recipe expected for reduction".into()) };
            if let crate::Attribute::SymbolRef(names) = &r {
                let name = names.last().map_or("", |n| n.trim_matches('"'));
                if v.nearest_symbol(name).is_none_or(|d| ssa.name(d) != "acc.reduction.recipe") {
                    return Err(alloc::format!("expected symbol reference {r} to point to a reduction declaration"));
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reduction_accept_0 {
            input: r#"acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
^bb0(%arg0: memref<i64>):
  %c0_i64 = arith.constant 0 : i64
  %alloca = memref.alloca() : memref<i64>
  memref.store %c0_i64, %alloca[] : memref<i64>
  acc.yield %alloca : memref<i64>
} combiner {
^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
  %0 = memref.load %arg0[] : memref<i64>
  %1 = memref.load %arg1[] : memref<i64>
  %2 = arith.addi %0, %1 : i64
  memref.store %2, %arg0[] : memref<i64>
  acc.yield %arg0 : memref<i64>
}

func.func @acc_reduc_test(%a : memref<i64>) -> () {
  %reduction_a = acc.reduction varPtr(%a : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
  acc.serial reduction(%reduction_a : memref<i64>) {
  }
  return
}
"#,
            custom: r#"module {
  acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
  ^bb0(%arg0: memref<i64>):
    %c0_i64 = arith.constant 0 : i64
    %alloca = memref.alloca() : memref<i64>
    memref.store %c0_i64, %alloca[] : memref<i64>
    acc.yield %alloca : memref<i64>
  } combiner {
  ^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
    %0 = memref.load %arg0[] : memref<i64>
    %1 = memref.load %arg1[] : memref<i64>
    %2 = arith.addi %0, %1 : i64
    memref.store %2, %arg0[] : memref<i64>
    acc.yield %arg0 : memref<i64>
  }
  func.func @acc_reduc_test(%arg0: memref<i64>) {
    %0 = acc.reduction varPtr(%arg0 : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
    acc.serial reduction(%0 : memref<i64>) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.serial"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduction_accept_1 {
            input: r#"acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
^bb0(%arg0: memref<i64>):
  %c0_i64 = arith.constant 0 : i64
  %alloca = memref.alloca() : memref<i64>
  memref.store %c0_i64, %alloca[] : memref<i64>
  acc.yield %alloca : memref<i64>
} combiner {
^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
  %0 = memref.load %arg0[] : memref<i64>
  %1 = memref.load %arg1[] : memref<i64>
  %2 = arith.addi %0, %1 : i64
  memref.store %2, %arg0[] : memref<i64>
  acc.yield %arg0 : memref<i64>
}

func.func @acc_kernels_reduc_test(%a : memref<i64>) -> () {
  %reduction_a = acc.reduction varPtr(%a : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
  acc.kernels reduction(%reduction_a : memref<i64>) {
  }
  return
}
"#,
            custom: r#"module {
  acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
  ^bb0(%arg0: memref<i64>):
    %c0_i64 = arith.constant 0 : i64
    %alloca = memref.alloca() : memref<i64>
    memref.store %c0_i64, %alloca[] : memref<i64>
    acc.yield %alloca : memref<i64>
  } combiner {
  ^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
    %0 = memref.load %arg0[] : memref<i64>
    %1 = memref.load %arg1[] : memref<i64>
    %2 = arith.addi %0, %1 : i64
    memref.store %2, %arg0[] : memref<i64>
    acc.yield %arg0 : memref<i64>
  }
  func.func @acc_kernels_reduc_test(%arg0: memref<i64>) {
    %0 = acc.reduction varPtr(%arg0 : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
    acc.kernels reduction(%0 : memref<i64>) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_kernels_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.kernels"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduction_accept_2 {
            input: r#"acc.reduction.recipe @reduction_add_memref_f64 : memref<f64> reduction_operator <add> init {
^bb0(%arg0: memref<f64>):
  %cst = arith.constant 0.000000e+00 : f64
  %0 = memref.alloca() : memref<f64>
  memref.store %cst, %0[] : memref<f64>
  acc.yield %0 : memref<f64>
} combiner {
^bb0(%arg0: memref<f64>, %arg1: memref<f64>):
  %0 = memref.load %arg0[] : memref<f64>
  %1 = memref.load %arg1[] : memref<f64>
  %2 = arith.addf %0, %1 fastmath<contract> : f64
  memref.store %2, %arg0[] : memref<f64>
  acc.yield %arg0 : memref<f64>
}
func.func @par_reduction_clause_(%arg0: memref<f64>) {
  %cst = arith.constant 1.000000e+00 : f64
  %0 = acc.reduction varPtr(%arg0 : memref<f64>) recipe(@reduction_add_memref_f64) -> memref<f64> {name = "tmp"}
  acc.parallel reduction(%0 : memref<f64>) {
    %1 = memref.load %0[] : memref<f64>
    %2 = arith.addf %1, %cst fastmath<contract> : f64
    memref.store %2, %0[] : memref<f64>
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.reduction.recipe @reduction_add_memref_f64 : memref<f64> reduction_operator <add> init {
  ^bb0(%arg0: memref<f64>):
    %cst = arith.constant 0.000000e+00 : f64
    %alloca = memref.alloca() : memref<f64>
    memref.store %cst, %alloca[] : memref<f64>
    acc.yield %alloca : memref<f64>
  } combiner {
  ^bb0(%arg0: memref<f64>, %arg1: memref<f64>):
    %0 = memref.load %arg0[] : memref<f64>
    %1 = memref.load %arg1[] : memref<f64>
    %2 = arith.addf %0, %1 fastmath<contract> : f64
    memref.store %2, %arg0[] : memref<f64>
    acc.yield %arg0 : memref<f64>
  }
  func.func @par_reduction_clause_(%arg0: memref<f64>) {
    %cst = arith.constant 1.000000e+00 : f64
    %0 = acc.reduction varPtr(%arg0 : memref<f64>) recipe(@reduction_add_memref_f64) -> memref<f64> {name = "tmp"}
    acc.parallel reduction(%0 : memref<f64>) {
      %1 = memref.load %0[] : memref<f64>
      %2 = arith.addf %1, %cst fastmath<contract> : f64
      memref.store %2, %0[] : memref<f64>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_f64", type = memref<f64>}> ({
  ^bb0(%arg3: memref<f64>):
    %7 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f64>
    "memref.store"(%7, %8) : (f64, memref<f64>) -> ()
    "acc.yield"(%8) : (memref<f64>) -> ()
  }, {
  ^bb0(%arg1: memref<f64>, %arg2: memref<f64>):
    %4 = "memref.load"(%arg1) : (memref<f64>) -> f64
    %5 = "memref.load"(%arg2) : (memref<f64>) -> f64
    %6 = "arith.addf"(%4, %5) <{fastmath = #arith.fastmath<contract>}> : (f64, f64) -> f64
    "memref.store"(%6, %arg1) : (f64, memref<f64>) -> ()
    "acc.yield"(%arg1) : (memref<f64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<f64>) -> (), sym_name = "par_reduction_clause_"}> ({
  ^bb0(%arg0: memref<f64>):
    %0 = "arith.constant"() <{value = 1.000000e+00 : f64}> : () -> f64
    %1 = "acc.reduction"(%arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "tmp", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_f64, structured = true, varType = f64}> : (memref<f64>) -> memref<f64>
    "acc.parallel"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
      %2 = "memref.load"(%1) : (memref<f64>) -> f64
      %3 = "arith.addf"(%2, %0) <{fastmath = #arith.fastmath<contract>}> : (f64, f64) -> f64
      "memref.store"(%3, %1) : (f64, memref<f64>) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<f64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduction_cover_2 {
            input: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64}> : (memref<i64>, memref<i64>) -> memref<i64>
    "acc.serial"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
  ^bb0(%arg0: memref<i64>):
    %c0_i64 = arith.constant 0 : i64
    %alloca = memref.alloca() : memref<i64>
    memref.store %c0_i64, %alloca[] : memref<i64>
    acc.yield %alloca : memref<i64>
  } combiner {
  ^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
    %0 = memref.load %arg0[] : memref<i64>
    %1 = memref.load %arg1[] : memref<i64>
    %2 = arith.addi %0, %1 : i64
    memref.store %2, %arg0[] : memref<i64>
    acc.yield %arg0 : memref<i64>
  }
  func.func @acc_reduc_test(%arg0: memref<i64>) {
    %0 = acc.reduction varPtr(%arg0 : memref<i64>) varPtrPtr(%arg0 : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
    acc.serial reduction(%0 : memref<i64>) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64}> : (memref<i64>, memref<i64>) -> memref<i64>
    "acc.serial"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify reduction_cover_3 {
            input: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 1>, recipe = @reduction_add_memref_i64, structured = true, varType = i64}> : (memref<i64>, memref<i64>) -> memref<i64>
    "acc.serial"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.reduction' op operand #1 must be variadic of integer or index, but got 'memref<i64>'"#,
        }
        reject_verify reduction_cover_4 {
            input: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64}> : (memref<i64>, memref<i64>) -> memref<i64>
    "acc.serial"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.reduction' op operand #1 must be variadic of Type for representing acc data clause bounds information, but got 'memref<i64>'"#,
        }
        reject_verify reduction_cover_5 {
            input: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.serial"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.reduction' op recipe expected for reduction"#,
        }
        accept reduction_cover_0 {
            input: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64, asyncOnly = []}> : (memref<i64>) -> memref<i64>
    "acc.serial"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
  ^bb0(%arg0: memref<i64>):
    %c0_i64 = arith.constant 0 : i64
    %alloca = memref.alloca() : memref<i64>
    memref.store %c0_i64, %alloca[] : memref<i64>
    acc.yield %alloca : memref<i64>
  } combiner {
  ^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
    %0 = memref.load %arg0[] : memref<i64>
    %1 = memref.load %arg1[] : memref<i64>
    %2 = arith.addi %0, %1 : i64
    memref.store %2, %arg0[] : memref<i64>
    acc.yield %arg0 : memref<i64>
  }
  func.func @acc_reduc_test(%arg0: memref<i64>) {
    %0 = acc.reduction varPtr(%arg0 : memref<i64>) async() recipe(@reduction_add_memref_i64) -> memref<i64>
    acc.serial reduction(%0 : memref<i64>) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0) <{asyncOnly = [], dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.serial"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduction_cover_1 {
            input: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64, asyncOperandsDeviceType = []}> : (memref<i64>) -> memref<i64>
    "acc.serial"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
  ^bb0(%arg0: memref<i64>):
    %c0_i64 = arith.constant 0 : i64
    %alloca = memref.alloca() : memref<i64>
    memref.store %c0_i64, %alloca[] : memref<i64>
    acc.yield %alloca : memref<i64>
  } combiner {
  ^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
    %0 = memref.load %arg0[] : memref<i64>
    %1 = memref.load %arg1[] : memref<i64>
    %2 = arith.addi %0, %1 : i64
    memref.store %2, %arg0[] : memref<i64>
    acc.yield %arg0 : memref<i64>
  }
  func.func @acc_reduc_test(%arg0: memref<i64>) {
    %0 = acc.reduction varPtr(%arg0 : memref<i64>) async() recipe(@reduction_add_memref_i64) -> memref<i64>
    acc.serial reduction(%0 : memref<i64>) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0) <{asyncOperandsDeviceType = [], dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.serial"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
