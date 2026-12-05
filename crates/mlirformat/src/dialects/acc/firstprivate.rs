#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.firstprivate`: Represents firstprivate semantic for the acc firstprivate clause.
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
    "acc.firstprivate",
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
pub struct FirstprivateOp<'a> {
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

impl<'a> crate::VerifyOp<'a> for FirstprivateOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            // `checkRecipe` (no type upstream is a `MappableType`, which would need none)
            let Some(r) = crate::Op::prop(self, "recipe") else { return Err("recipe expected for firstprivate".into()) };
            if let crate::Attribute::SymbolRef(names) = &r {
                let name = names.last().map_or("", |n| n.trim_matches('"'));
                if v.nearest_symbol(name).is_none_or(|d| ssa.name(d) != "acc.firstprivate.recipe") {
                    return Err(alloc::format!("expected symbol reference {r} to point to a firstprivate declaration"));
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
        accept firstprivate_accept_0 {
            input: r#"acc.firstprivate.recipe @memref_i32 : memref<i32> init {
^bb0(%arg0: memref<i32>):
  %0 = memref.alloca() : memref<i32>
  acc.yield %0 : memref<i32>
} copy {
^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
  %0 = memref.load %arg0[] : memref<i32>
  memref.store %0, %arg1[] : memref<i32>
  acc.terminator
}

func.func @test_acc_firstprivate(%arg0: memref<10xi32>, %arg1: memref<i32>, %cond: i1) {
  %c0_i32 = arith.constant 0 : i32
  %c1 = arith.constant 1 : index
  %c10 = arith.constant 10 : index

  %copyin = acc.copyin varPtr(%arg0 : memref<10xi32>) -> memref<10xi32>
  %firstprivate = acc.firstprivate varPtr(%arg1 : memref<i32>) recipe(@memref_i32) -> memref<i32>


  acc.parallel dataOperands(%copyin : memref<10xi32>) firstprivate(%firstprivate : memref<i32>) if(%cond) {
    %load = memref.load %firstprivate[] : memref<i32>
    %ub = arith.index_cast %load : i32 to index
    scf.for %i = %c1 to %ub step %c1 {
      memref.store %c0_i32, %copyin[%i] : memref<10xi32>
    }
    acc.yield
  }

  acc.copyout accPtr(%copyin : memref<10xi32>) to varPtr(%arg0 : memref<10xi32>)
  return
}
"#,
            custom: r#"module {
  acc.firstprivate.recipe @memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  } copy {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %arg1[] : memref<i32>
    acc.terminator
  }
  func.func @test_acc_firstprivate(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1) {
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.copyin varPtr(%arg0 : memref<10xi32>) -> memref<10xi32>
    %1 = acc.firstprivate varPtr(%arg1 : memref<i32>) recipe(@memref_i32) -> memref<i32>
    acc.parallel dataOperands(%0 : memref<10xi32>) firstprivate(%1 : memref<i32>) if(%arg2) {
      %2 = memref.load %1[] : memref<i32>
      %3 = arith.index_cast %2 : i32 to index
      scf.for %arg3 = %c1 to %3 step %c1 {
        memref.store %c0_i32, %0[%arg3] : memref<10xi32>
      }
      acc.yield
    }
    acc.copyout accPtr(%0 : memref<10xi32>) to varPtr(%arg0 : memref<10xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "memref_i32", type = memref<i32>}> ({
  ^bb0(%arg6: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg4: memref<i32>, %arg5: memref<i32>):
    %7 = "memref.load"(%arg4) : (memref<i32>) -> i32
    "memref.store"(%7, %arg5) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xi32>, memref<i32>, i1) -> (), sym_name = "test_acc_firstprivate"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    %4 = "acc.firstprivate"(%arg1) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%arg2, %4, %3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1>}> ({
      %5 = "memref.load"(%4) : (memref<i32>) -> i32
      %6 = "arith.index_cast"(%5) : (i32) -> index
      "scf.for"(%1, %6, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%0, %3, %arg3) : (i32, memref<10xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (i1, memref<i32>, memref<10xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept firstprivate_accept_1 {
            input: r#"acc.firstprivate.recipe @firstprivatization_memref_i32 : memref<i32> init {
^bb0(%arg0: memref<i32>):
  %0 = memref.alloca() : memref<i32>
  acc.yield %0 : memref<i32>
} copy {
^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
  %0 = memref.load %arg0[] : memref<i32>
  memref.store %0, %arg1[] : memref<i32>
  acc.terminator
} destroy {
^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
  memref.dealloc %arg1 : memref<i32>  
  acc.terminator
}
acc.private.recipe @privatization_memref_i32 : memref<i32> init {
^bb0(%arg0: memref<i32>):
  %0 = memref.alloca() : memref<i32>
  acc.yield %0 : memref<i32>
}


func.func @firstpriv() {
  %c1336 = arith.constant 1336 : i32
  %alloc = memref.alloca() : memref<i32>
  memref.store %c1336, %alloc[] : memref<i32>
  %fp = acc.firstprivate varPtr(%alloc : memref<i32>) recipe(@firstprivatization_memref_i32) -> memref<i32> {implicit = true, name = "t"}
  acc.parallel firstprivate(%fp : memref<i32>) {
    %c1 = arith.constant 1 : i32
    %v = memref.load %fp[] : memref<i32>
    %add = arith.addi %v, %c1 : i32
    memref.store %add, %fp[] : memref<i32>
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.firstprivate.recipe @firstprivatization_memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  } copy {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %arg1[] : memref<i32>
    acc.terminator
  } destroy {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    memref.dealloc %arg1 : memref<i32>
    acc.terminator
  }
  acc.private.recipe @privatization_memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  }
  func.func @firstpriv() {
    %c1336_i32 = arith.constant 1336 : i32
    %alloca = memref.alloca() : memref<i32>
    memref.store %c1336_i32, %alloca[] : memref<i32>
    %0 = acc.firstprivate varPtr(%alloca : memref<i32>) recipe(@firstprivatization_memref_i32) -> memref<i32> {implicit = true, name = "t"}
    acc.parallel firstprivate(%0 : memref<i32>) {
      %c1_i32 = arith.constant 1 : i32
      %1 = memref.load %0[] : memref<i32>
      %2 = arith.addi %1, %c1_i32 : i32
      memref.store %2, %0[] : memref<i32>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "firstprivatization_memref_i32", type = memref<i32>}> ({
  ^bb0(%arg5: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg3: memref<i32>, %arg4: memref<i32>):
    %7 = "memref.load"(%arg3) : (memref<i32>) -> i32
    "memref.store"(%7, %arg4) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  ^bb0(%arg1: memref<i32>, %arg2: memref<i32>):
    "memref.dealloc"(%arg2) : (memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.private.recipe"() <{sym_name = "privatization_memref_i32", type = memref<i32>}> ({
  ^bb0(%arg0: memref<i32>):
    %6 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%6) : (memref<i32>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "firstpriv"}> ({
    %0 = "arith.constant"() <{value = 1336 : i32}> : () -> i32
    %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "memref.store"(%0, %1) : (i32, memref<i32>) -> ()
    %2 = "acc.firstprivate"(%1) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "t", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @firstprivatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>}> ({
      %3 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %4 = "memref.load"(%2) : (memref<i32>) -> i32
      %5 = "arith.addi"(%4, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "memref.store"(%5, %2) : (i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept firstprivate_accept_2 {
            input: r#"acc.firstprivate.recipe @firstprivatization_two_allocs : memref<i32> init {
^bb0(%arg0: memref<i32>):
  %c42 = arith.constant 42 : i32
  %0 = memref.alloca() {acc.var_name = #acc.var_name<"<acc.varname.placeholder>">} : memref<i32>
  memref.store %c42, %0[] : memref<i32>
  %1 = memref.alloca() {acc.var_name = #acc.var_name<"<acc.varname.placeholder>">} : memref<i32>
  %v = memref.load %0[] : memref<i32>
  memref.store %v, %1[] : memref<i32>
  acc.yield %1 : memref<i32>
} copy {
^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
  %0 = memref.load %arg0[] : memref<i32>
  memref.store %0, %arg1[] : memref<i32>
  acc.terminator
}


func.func @firstpriv_two_allocs() {
  %alloc = memref.alloca() : memref<i32>
  %fp = acc.firstprivate varPtr(%alloc : memref<i32>) recipe(@firstprivatization_two_allocs) -> memref<i32> {name = "t"}
  acc.parallel firstprivate(%fp : memref<i32>) {
    acc.yield
  }
  return
}


func.func @firstpriv_two_allocs_no_name() {
  %alloc = memref.alloca() : memref<i32>
  %fp = acc.firstprivate varPtr(%alloc : memref<i32>) recipe(@firstprivatization_two_allocs) -> memref<i32> {name = ""}
  acc.parallel firstprivate(%fp : memref<i32>) {
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.firstprivate.recipe @firstprivatization_two_allocs : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %c42_i32 = arith.constant 42 : i32
    %alloca = memref.alloca() {acc.var_name = #acc.var_name<"<acc.varname.placeholder>">} : memref<i32>
    memref.store %c42_i32, %alloca[] : memref<i32>
    %alloca_0 = memref.alloca() {acc.var_name = #acc.var_name<"<acc.varname.placeholder>">} : memref<i32>
    %0 = memref.load %alloca[] : memref<i32>
    memref.store %0, %alloca_0[] : memref<i32>
    acc.yield %alloca_0 : memref<i32>
  } copy {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %arg1[] : memref<i32>
    acc.terminator
  }
  func.func @firstpriv_two_allocs() {
    %alloca = memref.alloca() : memref<i32>
    %0 = acc.firstprivate varPtr(%alloca : memref<i32>) recipe(@firstprivatization_two_allocs) -> memref<i32> {name = "t"}
    acc.parallel firstprivate(%0 : memref<i32>) {
      acc.yield
    }
    return
  }
  func.func @firstpriv_two_allocs_no_name() {
    %alloca = memref.alloca() : memref<i32>
    %0 = acc.firstprivate varPtr(%alloca : memref<i32>) recipe(@firstprivatization_two_allocs) -> memref<i32> {name = ""}
    acc.parallel firstprivate(%0 : memref<i32>) {
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "firstprivatization_two_allocs", type = memref<i32>}> ({
  ^bb0(%arg2: memref<i32>):
    %5 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    %6 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> {acc.var_name = #acc.var_name<"<acc.varname.placeholder>">} : () -> memref<i32>
    "memref.store"(%5, %6) : (i32, memref<i32>) -> ()
    %7 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> {acc.var_name = #acc.var_name<"<acc.varname.placeholder>">} : () -> memref<i32>
    %8 = "memref.load"(%6) : (memref<i32>) -> i32
    "memref.store"(%8, %7) : (i32, memref<i32>) -> ()
    "acc.yield"(%7) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %4 = "memref.load"(%arg0) : (memref<i32>) -> i32
    "memref.store"(%4, %arg1) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "firstpriv_two_allocs"}> ({
    %2 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    %3 = "acc.firstprivate"(%2) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "t", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @firstprivatization_two_allocs, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>}> ({
      "acc.yield"() : () -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "firstpriv_two_allocs_no_name"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    %1 = "acc.firstprivate"(%0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @firstprivatization_two_allocs, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>}> ({
      "acc.yield"() : () -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept firstprivate_cover_3 {
            input: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "memref_i32", type = memref<i32>}> ({
  ^bb0(%arg6: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg4: memref<i32>, %arg5: memref<i32>):
    %7 = "memref.load"(%arg4) : (memref<i32>) -> i32
    "memref.store"(%7, %arg5) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xi32>, memref<i32>, i1) -> (), sym_name = "test_acc_firstprivate"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    %4 = "acc.firstprivate"(%arg1, %arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, recipe = @memref_i32, structured = true, varType = i32}> : (memref<i32>, memref<10xi32>) -> memref<i32>
    "acc.parallel"(%arg2, %4, %3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1>}> ({
      %5 = "memref.load"(%4) : (memref<i32>) -> i32
      %6 = "arith.index_cast"(%5) : (i32) -> index
      "scf.for"(%1, %6, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%0, %3, %arg3) : (i32, memref<10xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (i1, memref<i32>, memref<10xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  acc.firstprivate.recipe @memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  } copy {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %arg1[] : memref<i32>
    acc.terminator
  }
  func.func @test_acc_firstprivate(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1) {
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.copyin varPtr(%arg0 : memref<10xi32>) -> memref<10xi32>
    %1 = acc.firstprivate varPtr(%arg1 : memref<i32>) varPtrPtr(%arg0 : memref<10xi32>) recipe(@memref_i32) -> memref<i32>
    acc.parallel dataOperands(%0 : memref<10xi32>) firstprivate(%1 : memref<i32>) if(%arg2) {
      %2 = memref.load %1[] : memref<i32>
      %3 = arith.index_cast %2 : i32 to index
      scf.for %arg3 = %c1 to %3 step %c1 {
        memref.store %c0_i32, %0[%arg3] : memref<10xi32>
      }
      acc.yield
    }
    acc.copyout accPtr(%0 : memref<10xi32>) to varPtr(%arg0 : memref<10xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "memref_i32", type = memref<i32>}> ({
  ^bb0(%arg6: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg4: memref<i32>, %arg5: memref<i32>):
    %7 = "memref.load"(%arg4) : (memref<i32>) -> i32
    "memref.store"(%7, %arg5) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xi32>, memref<i32>, i1) -> (), sym_name = "test_acc_firstprivate"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    %4 = "acc.firstprivate"(%arg1, %arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, recipe = @memref_i32, structured = true, varType = i32}> : (memref<i32>, memref<10xi32>) -> memref<i32>
    "acc.parallel"(%arg2, %4, %3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1>}> ({
      %5 = "memref.load"(%4) : (memref<i32>) -> i32
      %6 = "arith.index_cast"(%5) : (i32) -> index
      "scf.for"(%1, %6, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%0, %3, %arg3) : (i32, memref<10xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (i1, memref<i32>, memref<10xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify firstprivate_cover_4 {
            input: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "memref_i32", type = memref<i32>}> ({
  ^bb0(%arg6: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg4: memref<i32>, %arg5: memref<i32>):
    %7 = "memref.load"(%arg4) : (memref<i32>) -> i32
    "memref.store"(%7, %arg5) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xi32>, memref<i32>, i1) -> (), sym_name = "test_acc_firstprivate"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    %4 = "acc.firstprivate"(%arg1, %arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, recipe = @memref_i32, structured = true, varType = i32}> : (memref<i32>, memref<10xi32>) -> memref<i32>
    "acc.parallel"(%arg2, %4, %3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1>}> ({
      %5 = "memref.load"(%4) : (memref<i32>) -> i32
      %6 = "arith.index_cast"(%5) : (i32) -> index
      "scf.for"(%1, %6, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%0, %3, %arg3) : (i32, memref<10xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (i1, memref<i32>, memref<10xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.firstprivate' op operand #1 must be variadic of Type for representing acc data clause bounds information, but got 'memref<10xi32>'"#,
        }
        reject_verify firstprivate_cover_5 {
            input: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "memref_i32", type = memref<i32>}> ({
  ^bb0(%arg6: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg4: memref<i32>, %arg5: memref<i32>):
    %7 = "memref.load"(%arg4) : (memref<i32>) -> i32
    "memref.store"(%7, %arg5) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xi32>, memref<i32>, i1) -> (), sym_name = "test_acc_firstprivate"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    %4 = "acc.firstprivate"(%arg1) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%arg2, %4, %3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1>}> ({
      %5 = "memref.load"(%4) : (memref<i32>) -> i32
      %6 = "arith.index_cast"(%5) : (i32) -> index
      "scf.for"(%1, %6, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%0, %3, %arg3) : (i32, memref<10xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (i1, memref<i32>, memref<10xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.firstprivate' op recipe expected for firstprivate"#,
        }
        accept firstprivate_cover_0 {
            input: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "memref_i32", type = memref<i32>}> ({
  ^bb0(%arg6: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg4: memref<i32>, %arg5: memref<i32>):
    %7 = "memref.load"(%arg4) : (memref<i32>) -> i32
    "memref.store"(%7, %arg5) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xi32>, memref<i32>, i1) -> (), sym_name = "test_acc_firstprivate"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    %4 = "acc.firstprivate"(%arg1) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @memref_i32, structured = true, varType = i32, asyncOnly = []}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%arg2, %4, %3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1>}> ({
      %5 = "memref.load"(%4) : (memref<i32>) -> i32
      %6 = "arith.index_cast"(%5) : (i32) -> index
      "scf.for"(%1, %6, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%0, %3, %arg3) : (i32, memref<10xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (i1, memref<i32>, memref<10xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  acc.firstprivate.recipe @memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  } copy {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %arg1[] : memref<i32>
    acc.terminator
  }
  func.func @test_acc_firstprivate(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1) {
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.copyin varPtr(%arg0 : memref<10xi32>) -> memref<10xi32>
    %1 = acc.firstprivate varPtr(%arg1 : memref<i32>) async() recipe(@memref_i32) -> memref<i32>
    acc.parallel dataOperands(%0 : memref<10xi32>) firstprivate(%1 : memref<i32>) if(%arg2) {
      %2 = memref.load %1[] : memref<i32>
      %3 = arith.index_cast %2 : i32 to index
      scf.for %arg3 = %c1 to %3 step %c1 {
        memref.store %c0_i32, %0[%arg3] : memref<10xi32>
      }
      acc.yield
    }
    acc.copyout accPtr(%0 : memref<10xi32>) to varPtr(%arg0 : memref<10xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "memref_i32", type = memref<i32>}> ({
  ^bb0(%arg6: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg4: memref<i32>, %arg5: memref<i32>):
    %7 = "memref.load"(%arg4) : (memref<i32>) -> i32
    "memref.store"(%7, %arg5) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xi32>, memref<i32>, i1) -> (), sym_name = "test_acc_firstprivate"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    %4 = "acc.firstprivate"(%arg1) <{asyncOnly = [], dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%arg2, %4, %3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1>}> ({
      %5 = "memref.load"(%4) : (memref<i32>) -> i32
      %6 = "arith.index_cast"(%5) : (i32) -> index
      "scf.for"(%1, %6, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%0, %3, %arg3) : (i32, memref<10xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (i1, memref<i32>, memref<10xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept firstprivate_cover_1 {
            input: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "memref_i32", type = memref<i32>}> ({
  ^bb0(%arg6: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg4: memref<i32>, %arg5: memref<i32>):
    %7 = "memref.load"(%arg4) : (memref<i32>) -> i32
    "memref.store"(%7, %arg5) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xi32>, memref<i32>, i1) -> (), sym_name = "test_acc_firstprivate"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    %4 = "acc.firstprivate"(%arg1, %arg2) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 1>, recipe = @memref_i32, structured = true, varType = i32}> : (memref<i32>, i1) -> memref<i32>
    "acc.parallel"(%arg2, %4, %3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1>}> ({
      %5 = "memref.load"(%4) : (memref<i32>) -> i32
      %6 = "arith.index_cast"(%5) : (i32) -> index
      "scf.for"(%1, %6, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%0, %3, %arg3) : (i32, memref<10xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (i1, memref<i32>, memref<10xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  acc.firstprivate.recipe @memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  } copy {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %arg1[] : memref<i32>
    acc.terminator
  }
  func.func @test_acc_firstprivate(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1) {
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.copyin varPtr(%arg0 : memref<10xi32>) -> memref<10xi32>
    %1 = acc.firstprivate varPtr(%arg1 : memref<i32>) async() recipe(@memref_i32) -> memref<i32>
    acc.parallel dataOperands(%0 : memref<10xi32>) firstprivate(%1 : memref<i32>) if(%arg2) {
      %2 = memref.load %1[] : memref<i32>
      %3 = arith.index_cast %2 : i32 to index
      scf.for %arg3 = %c1 to %3 step %c1 {
        memref.store %c0_i32, %0[%arg3] : memref<10xi32>
      }
      acc.yield
    }
    acc.copyout accPtr(%0 : memref<10xi32>) to varPtr(%arg0 : memref<10xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "memref_i32", type = memref<i32>}> ({
  ^bb0(%arg6: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg4: memref<i32>, %arg5: memref<i32>):
    %7 = "memref.load"(%arg4) : (memref<i32>) -> i32
    "memref.store"(%7, %arg5) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xi32>, memref<i32>, i1) -> (), sym_name = "test_acc_firstprivate"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    %4 = "acc.firstprivate"(%arg1, %arg2) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 1>, recipe = @memref_i32, structured = true, varType = i32}> : (memref<i32>, i1) -> memref<i32>
    "acc.parallel"(%arg2, %4, %3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1>}> ({
      %5 = "memref.load"(%4) : (memref<i32>) -> i32
      %6 = "arith.index_cast"(%5) : (i32) -> index
      "scf.for"(%1, %6, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%0, %3, %arg3) : (i32, memref<10xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (i1, memref<i32>, memref<10xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept firstprivate_cover_2 {
            input: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "memref_i32", type = memref<i32>}> ({
  ^bb0(%arg6: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg4: memref<i32>, %arg5: memref<i32>):
    %7 = "memref.load"(%arg4) : (memref<i32>) -> i32
    "memref.store"(%7, %arg5) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xi32>, memref<i32>, i1) -> (), sym_name = "test_acc_firstprivate"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    %4 = "acc.firstprivate"(%arg1) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @memref_i32, structured = true, varType = i32, asyncOperandsDeviceType = []}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%arg2, %4, %3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1>}> ({
      %5 = "memref.load"(%4) : (memref<i32>) -> i32
      %6 = "arith.index_cast"(%5) : (i32) -> index
      "scf.for"(%1, %6, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%0, %3, %arg3) : (i32, memref<10xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (i1, memref<i32>, memref<10xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  acc.firstprivate.recipe @memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  } copy {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %arg1[] : memref<i32>
    acc.terminator
  }
  func.func @test_acc_firstprivate(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1) {
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.copyin varPtr(%arg0 : memref<10xi32>) -> memref<10xi32>
    %1 = acc.firstprivate varPtr(%arg1 : memref<i32>) async() recipe(@memref_i32) -> memref<i32>
    acc.parallel dataOperands(%0 : memref<10xi32>) firstprivate(%1 : memref<i32>) if(%arg2) {
      %2 = memref.load %1[] : memref<i32>
      %3 = arith.index_cast %2 : i32 to index
      scf.for %arg3 = %c1 to %3 step %c1 {
        memref.store %c0_i32, %0[%arg3] : memref<10xi32>
      }
      acc.yield
    }
    acc.copyout accPtr(%0 : memref<10xi32>) to varPtr(%arg0 : memref<10xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "memref_i32", type = memref<i32>}> ({
  ^bb0(%arg6: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg4: memref<i32>, %arg5: memref<i32>):
    %7 = "memref.load"(%arg4) : (memref<i32>) -> i32
    "memref.store"(%7, %arg5) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xi32>, memref<i32>, i1) -> (), sym_name = "test_acc_firstprivate"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    %4 = "acc.firstprivate"(%arg1) <{asyncOperandsDeviceType = [], dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%arg2, %4, %3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1>}> ({
      %5 = "memref.load"(%4) : (memref<i32>) -> i32
      %6 = "arith.index_cast"(%5) : (i32) -> index
      "scf.for"(%1, %6, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%0, %3, %arg3) : (i32, memref<10xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (i1, memref<i32>, memref<10xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
