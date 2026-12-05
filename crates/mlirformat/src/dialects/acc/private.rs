#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.private`: Represents private semantics for acc private clause.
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
    "acc.private",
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
pub struct PrivateOp<'a> {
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
    #[attr(name = "dataClause", dialect = "acc<data_clause", default = "acc_private")]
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

impl<'a> crate::VerifyOp<'a> for PrivateOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            // `checkRecipe` (no type upstream is a `MappableType`, which would need none)
            let Some(r) = crate::Op::prop(self, "recipe") else { return Err("recipe expected for private".into()) };
            if let crate::Attribute::SymbolRef(names) = &r {
                let name = names.last().map_or("", |n| n.trim_matches('"'));
                if v.nearest_symbol(name).is_none_or(|d| ssa.name(d) != "acc.private.recipe") {
                    return Err(alloc::format!("expected symbol reference {r} to point to a private declaration"));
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
        accept private_accept_0 {
            input: r#"acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
^bb0(%arg0: memref<10xf32>):
  %0 = memref.alloc() : memref<10xf32>
  acc.yield %0 : memref<10xf32>
} destroy {
^bb0(%arg0: memref<10xf32>):
  memref.dealloc %arg0 : memref<10xf32> 
  acc.terminator
}

func.func @test(%a: memref<10xf32>) {
  %lb = arith.constant 0 : index
  %st = arith.constant 1 : index
  %c10 = arith.constant 10 : index
  %p1 = acc.private varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) recipe(@privatization_memref_10_f32) -> memref<10xf32>
  acc.serial private(%p1 : memref<10xf32>) {
    acc.loop control(%i : index) = (%lb : index) to (%c10 : index) step (%st : index) {
      %ci = memref.load %a[%i] : memref<10xf32>
      acc.yield
    } attributes {seq = [#acc.device_type<none>]}
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    %alloc = memref.alloc() : memref<10xf32>
    acc.yield %alloc : memref<10xf32>
  } destroy {
  ^bb0(%arg0: memref<10xf32>):
    memref.dealloc %arg0 : memref<10xf32>
    acc.terminator
  }
  func.func @test(%arg0: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.private varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) recipe(@privatization_memref_10_f32) -> memref<10xf32>
    acc.serial private(%0 : memref<10xf32>) {
      acc.loop control(%arg1 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      } attributes {seq = [#acc.device_type<none>]}
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg3: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg2: memref<10xf32>):
    "memref.dealloc"(%arg2) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.private"(%arg0) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_10_f32, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.serial"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg1: index):
        %4 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept private_accept_1 {
            input: r#"acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
^bb0(%arg0: memref<10xf32>):
  %0 = memref.alloc() : memref<10xf32>
  acc.yield %0 : memref<10xf32>
} destroy {
^bb0(%arg0: memref<10xf32>):
  memref.dealloc %arg0 : memref<10xf32> 
  acc.terminator
}

func.func @test(%a: memref<10xf32>) {
  %lb = arith.constant 0 : index
  %st = arith.constant 1 : index
  %c10 = arith.constant 10 : index
  %p1 = acc.private varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) recipe(@privatization_memref_10_f32) -> memref<10xf32>
  acc.parallel private(%p1 : memref<10xf32>) {
    acc.loop control(%i : index) = (%lb : index) to (%c10 : index) step (%st : index) {
      %ci = memref.load %a[%i] : memref<10xf32>
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    %alloc = memref.alloc() : memref<10xf32>
    acc.yield %alloc : memref<10xf32>
  } destroy {
  ^bb0(%arg0: memref<10xf32>):
    memref.dealloc %arg0 : memref<10xf32>
    acc.terminator
  }
  func.func @test(%arg0: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.private varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) recipe(@privatization_memref_10_f32) -> memref<10xf32>
    acc.parallel private(%0 : memref<10xf32>) {
      acc.loop control(%arg1 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      } attributes {independent = [#acc.device_type<none>]}
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg3: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg2: memref<10xf32>):
    "memref.dealloc"(%arg2) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.private"(%arg0) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_10_f32, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%0, %2, %1) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg1: index):
        %4 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept private_accept_2 {
            input: r#"acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
^bb0(%arg0: memref<10xf32>):
  %0 = memref.alloc() : memref<10xf32>
  acc.yield %0 : memref<10xf32>
} destroy {
^bb0(%arg0: memref<10xf32>):
  memref.dealloc %arg0 : memref<10xf32> 
  acc.terminator
}

func.func @test(%a: memref<10xf32>) {
  %lb = arith.constant 0 : index
  %st = arith.constant 1 : index
  %c10 = arith.constant 10 : index
  %p1 = acc.private varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) recipe(@privatization_memref_10_f32) -> memref<10xf32>
  acc.parallel {
    acc.loop private(%p1 : memref<10xf32>) control(%i : index) = (%lb : index) to (%c10 : index) step (%st : index) {
      %ci = memref.load %a[%i] : memref<10xf32>
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    %alloc = memref.alloc() : memref<10xf32>
    acc.yield %alloc : memref<10xf32>
  } destroy {
  ^bb0(%arg0: memref<10xf32>):
    memref.dealloc %arg0 : memref<10xf32>
    acc.terminator
  }
  func.func @test(%arg0: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.private varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) recipe(@privatization_memref_10_f32) -> memref<10xf32>
    acc.parallel {
      acc.loop private(%0 : memref<10xf32>) control(%arg1 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      } attributes {independent = [#acc.device_type<none>]}
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg3: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg2: memref<10xf32>):
    "memref.dealloc"(%arg2) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.private"(%arg0) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_10_f32, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "acc.loop"(%0, %2, %1, %3) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      ^bb0(%arg1: index):
        %4 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : (index, index, index, memref<10xf32>) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept private_cover_0 {
            input: r#"acc.private.recipe @privatization_memref_i64 : memref<i64> init {
^bb0(%arg0: memref<i64>):
  %0 = memref.alloca() : memref<i64>
  acc.yield %0 : memref<i64>
} destroy {
^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
  memref.dealloc %arg1 : memref<i64>
  acc.terminator
}


func.func @private_i64(%arg0 : memref<i64>) {
  %c16 = arith.constant 16 : index
  %c1 = arith.constant 1 : index
  %priv = acc.private varPtr(%arg0 : memref<i64>) recipe(@privatization_memref_i64) -> memref<i64> {implicit = true, name = ""}
  acc.loop private(%priv : memref<i64>) control(%siv : index) = (%c1 : index) to (%c16 : index) step (%c1 : index) {
    %iv_i64 = arith.index_cast %siv : index to i64
    memref.store %iv_i64, %priv[] : memref<i64>
    acc.yield
  } attributes {independent = [#acc.device_type<none>]}
  return
}


func.func @par_private_i64(%arg0 : memref<i64>) {
  %c16 = arith.constant 16 : index
  %c1 = arith.constant 1 : index
  %priv = acc.private varPtr(%arg0 : memref<i64>) recipe(@privatization_memref_i64) -> memref<i64> {implicit = true, name = ""}
  acc.parallel private(%priv : memref<i64>) {
    acc.loop control(%siv : index) = (%c1 : index) to (%c16 : index) step (%c1 : index) {
      %iv_i64 = arith.index_cast %siv : index to i64
      memref.store %iv_i64, %priv[] : memref<i64>
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_i64 : memref<i64> init {
  ^bb0(%arg0: memref<i64>):
    %alloca = memref.alloca() : memref<i64>
    acc.yield %alloca : memref<i64>
  } destroy {
  ^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
    memref.dealloc %arg1 : memref<i64>
    acc.terminator
  }
  func.func @private_i64(%arg0: memref<i64>) {
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    %0 = acc.private varPtr(%arg0 : memref<i64>) recipe(@privatization_memref_i64) -> memref<i64> {implicit = true, name = ""}
    acc.loop private(%0 : memref<i64>) control(%arg1 : index) = (%c1 : index) to (%c16 : index)  step (%c1 : index) {
      %1 = arith.index_cast %arg1 : index to i64
      memref.store %1, %0[] : memref<i64>
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    return
  }
  func.func @par_private_i64(%arg0: memref<i64>) {
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    %0 = acc.private varPtr(%arg0 : memref<i64>) recipe(@privatization_memref_i64) -> memref<i64> {implicit = true, name = ""}
    acc.parallel private(%0 : memref<i64>) {
      acc.loop control(%arg1 : index) = (%c1 : index) to (%c16 : index)  step (%c1 : index) {
        %1 = arith.index_cast %arg1 : index to i64
        memref.store %1, %0[] : memref<i64>
        acc.yield
      } attributes {independent = [#acc.device_type<none>]}
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg6: memref<i64>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "acc.yield"(%8) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg4: memref<i64>, %arg5: memref<i64>):
    "memref.dealloc"(%arg5) : (memref<i64>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "private_i64"}> ({
  ^bb0(%arg2: memref<i64>):
    %4 = "arith.constant"() <{value = 16 : index}> : () -> index
    %5 = "arith.constant"() <{value = 1 : index}> : () -> index
    %6 = "acc.private"(%arg2) <{dataClause = #acc<data_clause acc_private>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i64, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.loop"(%5, %4, %5, %6) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0>}> ({
    ^bb0(%arg3: index):
      %7 = "arith.index_cast"(%arg3) : (index) -> i64
      "memref.store"(%7, %6) : (i64, memref<i64>) -> ()
      "acc.yield"() : () -> ()
    }) : (index, index, index, memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "par_private_i64"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "arith.constant"() <{value = 16 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "acc.private"(%arg0) <{dataClause = #acc<data_clause acc_private>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i64, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.parallel"(%2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%1, %0, %1) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg1: index):
        %3 = "arith.index_cast"(%arg1) : (index) -> i64
        "memref.store"(%3, %2) : (i64, memref<i64>) -> ()
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept private_cover_3 {
            input: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg3: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg2: memref<10xf32>):
    "memref.dealloc"(%arg2) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.private"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, recipe = @privatization_memref_10_f32, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, memref<10xf32>) -> memref<10xf32>
    "acc.serial"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg1: index):
        %4 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    %alloc = memref.alloc() : memref<10xf32>
    acc.yield %alloc : memref<10xf32>
  } destroy {
  ^bb0(%arg0: memref<10xf32>):
    memref.dealloc %arg0 : memref<10xf32>
    acc.terminator
  }
  func.func @test(%arg0: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.private varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) varPtrPtr(%arg0 : memref<10xf32>) recipe(@privatization_memref_10_f32) -> memref<10xf32>
    acc.serial private(%0 : memref<10xf32>) {
      acc.loop control(%arg1 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      } attributes {seq = [#acc.device_type<none>]}
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg3: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg2: memref<10xf32>):
    "memref.dealloc"(%arg2) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.private"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, recipe = @privatization_memref_10_f32, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, memref<10xf32>) -> memref<10xf32>
    "acc.serial"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg1: index):
        %4 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify private_cover_4 {
            input: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg3: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg2: memref<10xf32>):
    "memref.dealloc"(%arg2) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.private"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 1>, recipe = @privatization_memref_10_f32, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, memref<10xf32>) -> memref<10xf32>
    "acc.serial"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg1: index):
        %4 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.private' op operand #1 must be variadic of integer or index, but got 'memref<10xf32>'"#,
        }
        reject_verify private_cover_5 {
            input: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg3: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg2: memref<10xf32>):
    "memref.dealloc"(%arg2) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.private"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, recipe = @privatization_memref_10_f32, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, memref<10xf32>) -> memref<10xf32>
    "acc.serial"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg1: index):
        %4 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.private' op operand #1 must be variadic of Type for representing acc data clause bounds information, but got 'memref<10xf32>'"#,
        }
        reject_verify private_cover_6 {
            input: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg3: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg2: memref<10xf32>):
    "memref.dealloc"(%arg2) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.private"(%arg0) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.serial"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg1: index):
        %4 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.private' op recipe expected for private"#,
        }
        accept private_cover_1 {
            input: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg3: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg2: memref<10xf32>):
    "memref.dealloc"(%arg2) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.private"(%arg0) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_10_f32, structured = true, varType = tensor<10xf32>, asyncOnly = []}> : (memref<10xf32>) -> memref<10xf32>
    "acc.serial"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg1: index):
        %4 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    %alloc = memref.alloc() : memref<10xf32>
    acc.yield %alloc : memref<10xf32>
  } destroy {
  ^bb0(%arg0: memref<10xf32>):
    memref.dealloc %arg0 : memref<10xf32>
    acc.terminator
  }
  func.func @test(%arg0: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.private varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) async() recipe(@privatization_memref_10_f32) -> memref<10xf32>
    acc.serial private(%0 : memref<10xf32>) {
      acc.loop control(%arg1 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      } attributes {seq = [#acc.device_type<none>]}
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg3: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg2: memref<10xf32>):
    "memref.dealloc"(%arg2) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.private"(%arg0) <{asyncOnly = [], dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_10_f32, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.serial"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg1: index):
        %4 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept private_cover_2 {
            input: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg3: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg2: memref<10xf32>):
    "memref.dealloc"(%arg2) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.private"(%arg0) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_10_f32, structured = true, varType = tensor<10xf32>, asyncOperandsDeviceType = []}> : (memref<10xf32>) -> memref<10xf32>
    "acc.serial"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg1: index):
        %4 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    %alloc = memref.alloc() : memref<10xf32>
    acc.yield %alloc : memref<10xf32>
  } destroy {
  ^bb0(%arg0: memref<10xf32>):
    memref.dealloc %arg0 : memref<10xf32>
    acc.terminator
  }
  func.func @test(%arg0: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.private varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) async() recipe(@privatization_memref_10_f32) -> memref<10xf32>
    acc.serial private(%0 : memref<10xf32>) {
      acc.loop control(%arg1 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      } attributes {seq = [#acc.device_type<none>]}
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg3: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg2: memref<10xf32>):
    "memref.dealloc"(%arg2) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.private"(%arg0) <{asyncOperandsDeviceType = [], dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_10_f32, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.serial"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg1: index):
        %4 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
