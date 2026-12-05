#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.simd`: simd construct
///
/// The simd construct can be applied to a loop to indicate that the loop can be
/// transformed into a SIMD loop (that is, multiple iterations of the loop can
/// be executed concurrently using SIMD instructions).
///
/// The body region can only contain a single block which must contain a single
/// operation. This operation must be another compatible loop wrapper or an
/// `omp.loop_nest`.
///
/// ```text
/// omp.simd <clauses> {
///   omp.loop_nest (%i1, %i2) : index = (%c0, %c0) to (%c10, %c10) step (%c1, %c1) {
///     %a = load %arrA[%i1, %i2] : memref<?x?xf32>
///     %b = load %arrB[%i1, %i2] : memref<?x?xf32>
///     %sum = arith.addf %a, %b : f32
///     store %sum, %arrC[%i1, %i2] : memref<?x?xf32>
///     omp.yield
///   }
/// }
/// ```
///
/// When an if clause is present and evaluates to false, the preferred number of
/// iterations to be executed concurrently is one, regardless of whether
/// a simdlen clause is specified.
///
/// The `alignments` attribute additionally specifies alignment of each
/// corresponding aligned operand. Note that `aligned_vars` and `alignments`
/// must contain the same number of elements.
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
/// The optional `nontemporal` attribute specifies variables which have low
/// temporal locality across the iterations where they are accessed.
///
/// The optional `order` attribute specifies which order the iterations of the
/// associated loops are executed in. Currently the only option for this
/// attribute is "concurrent".
///
/// Reductions can be performed by specifying the reduction modifer
/// (`default`, `inscan` or `task`) in `reduction_mod`, reduction accumulator
/// variables in `reduction_vars`, symbols referring to reduction declarations
/// in the `reduction_syms` attribute, and whether the reduction variable
/// should be passed into the reduction region by value or by reference in
/// `reduction_byref`. Each reduction is identified by the accumulator it uses
/// and accumulators must not be repeated in the same reduction. A private
/// variable corresponding to the accumulator is used in place of the
/// accumulator inside the body of the operation. The reduction declaration
/// specifies how to combine the values from each iteration, section, team,
/// thread or simd lane defined by the operation's region into the final value,
/// which is available in the accumulator after they all complete.
///
/// The `safelen` clause specifies that no two concurrent iterations within a
/// SIMD chunk can have a distance in the logical iteration space that is
/// greater than or equal to the value given in the clause.
///
/// When a `simdlen` clause is present, the preferred number of iterations to be
/// executed concurrently is the value provided to the `simdlen` clause.
///
#[mlir::op(
    "omp.simd",
    custom,
    verifier,
    traits(
        AttrSizedOperandSegments,
        HasRecursiveMemoryEffects,
        NoTerminator,
        SingleBlock
    ),
    ods(
        "order" = C::DialectCases(
            "omp.orderkind",
            Pick::OneOf(&["concurrent"])
        ),
        "order_mod" = C::DialectCases(
            "omp.order_mod",
            Pick::OneOf(&[
                "reproducible",
                "unconstrained"
            ])
        ),
        "private_needs_barrier" = C::Unit,
        "reduction_mod" = C::DialectCases(
            "omp.reduction_modifier",
            Pick::OneOf(&[
                "defaultmod",
                "inscan",
                "task"
            ])
        ),
        "reduction_byref" = C::DenseArray {
            elem: Elem::Int(1),
            order: None,
            min: None
        },
        "safelen" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: Some(1),
            cases: None
        },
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
        "if_expr" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "linear_vars" = Tp::Not(&Tp::Token),
        "linear_step_vars" = Tp::Int(
            None,
            None
        ),
        "nontemporal_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "private_vars" = Tp::Not(&Tp::Token),
        "reduction_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ])
    )
)]
pub struct SimdOp<'a> {
    #[slot(aligned_vars_ty)]
    pub aligned_vars: Vec<ValueId>,
    #[slot(if_expr_ty)]
    pub if_expr: Vec<ValueId>,
    #[slot(linear_vars_ty)]
    pub linear_vars: Vec<ValueId>,
    #[slot(linear_step_vars_ty)]
    pub linear_step_vars: Vec<ValueId>,
    #[slot(nontemporal_vars_ty)]
    pub nontemporal_vars: Vec<ValueId>,
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    #[slot(reduction_vars_ty)]
    pub reduction_vars: Vec<ValueId>,
    pub alignments: Option<Attribute<'a>>,
    pub linear_var_types: Option<Attribute<'a>>,
    pub linear_modifiers: Option<Attribute<'a>>,
    #[attr(dialect = "omp<orderkind")]
    pub order: Option<Attribute<'a>>,
    #[attr(dialect = "omp<order_mod")]
    pub order_mod: Option<Attribute<'a>>,
    pub private_syms: Option<Attribute<'a>>,
    pub private_needs_barrier: bool,
    #[attr(dialect = "omp<reduction_modifier")]
    pub reduction_mod: Option<Attribute<'a>>,
    #[attr(dense = "i1")]
    pub reduction_byref: Option<Attribute<'a>>,
    pub reduction_syms: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub safelen: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub simdlen: Option<Attribute<'a>>,
    pub region: RegionId,
    pub aligned_vars_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_expr_ty: Type<'a>,
    pub linear_vars_ty: Vec<Type<'a>>,
    pub linear_step_vars_ty: Vec<Type<'a>>,
    pub nontemporal_vars_ty: Vec<Type<'a>>,
    pub private_vars_ty: Vec<Type<'a>>,
    pub reduction_vars_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for SimdOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::block_args(ssa, op, &["private_vars", "reduction_vars"])?;
            Ok(())
        })
    }
}

impl<'a> crate::Parse<'a> for SimdOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let (aligned_vars, aligned_vars_ty) = r.take("aligned_vars");
        let (if_expr, __if_expr_ty) = r.take("if_expr");
        let if_expr_ty = __if_expr_ty.into_iter().next().unwrap_or_default();
        let (linear_vars, linear_vars_ty) = r.take("linear_vars");
        let (linear_step_vars, linear_step_vars_ty) = r.take("linear_step_vars");
        let (nontemporal_vars, nontemporal_vars_ty) = r.take("nontemporal_vars");
        let (private_vars, private_vars_ty) = r.take("private_vars");
        let (reduction_vars, reduction_vars_ty) = r.take("reduction_vars");
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.simd` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = SimdOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = SimdOpParts { aligned_vars, if_expr, linear_vars, linear_step_vars, nontemporal_vars, private_vars, reduction_vars, region, aligned_vars_ty, if_expr_ty, linear_vars_ty, linear_step_vars_ty, nontemporal_vars_ty, private_vars_ty, reduction_vars_ty };
        Ok((op, SimdOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for SimdOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = SimdOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("aligned_vars", &parts.aligned_vars[..]), ("if_expr", &parts.if_expr[..]), ("linear_vars", &parts.linear_vars[..]), ("linear_step_vars", &parts.linear_step_vars[..]), ("nontemporal_vars", &parts.nontemporal_vars[..]), ("private_vars", &parts.private_vars[..]), ("reduction_vars", &parts.reduction_vars[..])]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept simd_accept_0 {
            input: r#"llvm.func @simd_linear(%lb : i32, %ub : i32, %step : i32, %x : !llvm.ptr) {




  omp.simd linear(%x : !llvm.ptr = %step : i32) {
    omp.loop_nest (%iv) : i32 = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  } {linear_var_types = [i32]}
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @simd_linear(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: !llvm.ptr) {
    omp.simd linear(%arg3 : !llvm.ptr = %arg2 : i32) {
      omp.loop_nest (%arg4) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    } {linear_var_types = [i32]}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "simd_linear", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: !llvm.ptr):
    "omp.simd"(%arg3, %arg2) <{linear_modifiers = [unit], linear_var_types = [i32], operandSegmentSizes = array<i32: 0, 0, 1, 1, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept simd_accept_1 {
            input: r#"llvm.func @simd_linear_i64_var_i32_step(%lb : i32, %ub : i32, %x : !llvm.ptr) {
  %step = llvm.mlir.constant(1 : i32) : i32




  omp.simd linear(%x : !llvm.ptr = %step : i32) {
    omp.loop_nest (%iv) : i32 = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  } {linear_var_types = [i64]}
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @simd_linear_i64_var_i32_step(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    omp.simd linear(%arg2 : !llvm.ptr = %0 : i32) {
      omp.loop_nest (%arg3) : i32 = (%arg0) to (%arg1) step (%0) {
        omp.yield
      }
    } {linear_var_types = [i64]}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "simd_linear_i64_var_i32_step", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    "omp.simd"(%arg2, %0) <{linear_modifiers = [unit], linear_var_types = [i64], operandSegmentSizes = array<i32: 0, 0, 1, 1, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %0) ({
      ^bb0(%arg3: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept simd_accept_2 {
            input: r#"llvm.func @simd_linear_f64_var_i32_step(%lb : i32, %ub : i32, %x : !llvm.ptr) {
  %step = llvm.mlir.constant(1 : i32) : i32




  omp.simd linear(%x : !llvm.ptr = %step : i32) {
    omp.loop_nest (%iv) : i32 = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  } {linear_var_types = [f64]}
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @simd_linear_f64_var_i32_step(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    omp.simd linear(%arg2 : !llvm.ptr = %0 : i32) {
      omp.loop_nest (%arg3) : i32 = (%arg0) to (%arg1) step (%0) {
        omp.yield
      }
    } {linear_var_types = [f64]}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "simd_linear_f64_var_i32_step", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    "omp.simd"(%arg2, %0) <{linear_modifiers = [unit], linear_var_types = [f64], operandSegmentSizes = array<i32: 0, 0, 1, 1, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %0) ({
      ^bb0(%arg3: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept simd_cover_0 {
            input: r#"func.func @omp_simd_pretty(%lb : index, %ub : index, %step : index) -> () {
  omp.simd {
    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_simd_pretty(%arg0: index, %arg1: index, %arg2: index) {
    omp.simd {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_simd_pretty"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.simd"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept simd_cover_1 {
            input: r#"func.func @omp_simd_pretty_simdlen(%lb : index, %ub : index, %step : index) -> () {
  omp.simd simdlen(2) {
    omp.loop_nest (%iv): index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_simd_pretty_simdlen(%arg0: index, %arg1: index, %arg2: index) {
    omp.simd simdlen(2) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_simd_pretty_simdlen"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.simd"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, simdlen = 2 : i64}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept simd_cover_2 {
            input: r#"func.func @omp_simd_pretty_safelen(%lb : index, %ub : index, %step : index) -> () {
  omp.simd safelen(2) {
    omp.loop_nest (%iv): index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_simd_pretty_safelen(%arg0: index, %arg1: index, %arg2: index) {
    omp.simd safelen(2) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_simd_pretty_safelen"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.simd"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, safelen = 2 : i64}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept simd_cover_3 {
            input: r#"func.func @omp_simd_pretty_if(%lb : index, %ub : index, %step : index, %if_cond : i1) -> () {
  omp.simd if(%if_cond) {
    omp.loop_nest (%iv): index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_simd_pretty_if(%arg0: index, %arg1: index, %arg2: index, %arg3: i1) {
    omp.simd if(%arg3) {
      omp.loop_nest (%arg4) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, i1) -> (), sym_name = "omp_simd_pretty_if"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: i1):
    "omp.simd"(%arg3) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept simd_cover_4 {
            input: r#"func.func @omp_simd_pretty_aligned(%lb : index, %ub : index, %step : index,
                                   %data_var : memref<i32>,
                                   %data_var1 : memref<i32>) -> () {
  omp.simd aligned(%data_var :  memref<i32> -> 32, %data_var1 : memref<i32> -> 128) {
    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_simd_pretty_aligned(%arg0: index, %arg1: index, %arg2: index, %arg3: memref<i32>, %arg4: memref<i32>) {
    omp.simd aligned(%arg3 : memref<i32> -> 32 : i64, %arg4 : memref<i32> -> 128 : i64) {
      omp.loop_nest (%arg5) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, memref<i32>, memref<i32>) -> (), sym_name = "omp_simd_pretty_aligned"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: memref<i32>, %arg4: memref<i32>):
    "omp.simd"(%arg3, %arg4) <{alignments = [32, 128], operandSegmentSizes = array<i32: 2, 0, 0, 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept simd_cover_5 {
            input: r#"func.func @omp_simd_pretty_nontemporal(%lb : index, %ub : index, %step : index,
                                       %data_var : memref<i32>,
                                       %data_var1 : memref<i32>) -> () {
  omp.simd nontemporal(%data_var, %data_var1 : memref<i32>, memref<i32>) {
    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_simd_pretty_nontemporal(%arg0: index, %arg1: index, %arg2: index, %arg3: memref<i32>, %arg4: memref<i32>) {
    omp.simd nontemporal(%arg3, %arg4 : memref<i32>, memref<i32>) {
      omp.loop_nest (%arg5) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, memref<i32>, memref<i32>) -> (), sym_name = "omp_simd_pretty_nontemporal"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: memref<i32>, %arg4: memref<i32>):
    "omp.simd"(%arg3, %arg4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 2, 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept simd_cover_6 {
            input: r#"func.func @omp_simd_pretty_order(%lb : index, %ub : index, %step : index) -> () {
  omp.simd order(concurrent) {
    omp.loop_nest (%iv): index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }
  omp.simd order(reproducible:concurrent) {
    omp.loop_nest (%iv): index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }
  omp.simd order(unconstrained:concurrent) {
    omp.loop_nest (%iv): index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_simd_pretty_order(%arg0: index, %arg1: index, %arg2: index) {
    omp.simd order(concurrent) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.simd order(reproducible:concurrent) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.simd order(unconstrained:concurrent) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_simd_pretty_order"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.simd"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, order = #omp<orderkind concurrent>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.simd"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, order = #omp<orderkind concurrent>, order_mod = #omp<order_mod reproducible>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.simd"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, order = #omp<orderkind concurrent>, order_mod = #omp<order_mod unconstrained>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept simd_cover_7 {
            input: r#"module attributes {omp.is_target_device = true} {
  omp.private {type = private} @simd_privatizer : !llvm.ptr init {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    omp.yield(%arg0 : !llvm.ptr)
  }

  llvm.func @test_target_simd() {
    omp.target kernel_type(generic) {
      %5 = llvm.mlir.constant(1 : i32) : i32
      %x = llvm.alloca %5 x i32 {bindc_name = "x"} : (i32) -> !llvm.ptr
      omp.simd private(@simd_privatizer %x -> %arg1 : !llvm.ptr) {
        omp.loop_nest (%arg2) : i32 = (%5) to (%5) inclusive step (%5) {
          omp.yield
        }
      }
      omp.terminator
    }
    llvm.return
  }

}
"#,
            custom: r#"module attributes {omp.is_target_device = true} {
  omp.private {type = private} @simd_privatizer : !llvm.ptr init {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    omp.yield(%arg0 : !llvm.ptr)
  }
  llvm.func @test_target_simd() {
    omp.target kernel_type(generic) {
      %0 = llvm.mlir.constant(1 : i32) : i32
      %1 = llvm.alloca %0 x i32 {bindc_name = "x"} : (i32) -> !llvm.ptr
      omp.simd private(@simd_privatizer %1 -> %arg0 : !llvm.ptr) {
        omp.loop_nest (%arg1) : i32 = (%0) to (%0) inclusive step (%0) {
          omp.yield
        }
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "simd_privatizer", type = !llvm.ptr}> ({
  ^bb0(%arg2: !llvm.ptr, %arg3: !llvm.ptr):
    "omp.yield"(%arg2) : (!llvm.ptr) -> ()
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_target_simd", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.target"() <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
      %1 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "x"} : (i32) -> !llvm.ptr
      "omp.simd"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0>, private_syms = [@simd_privatizer]}> ({
      ^bb0(%arg0: !llvm.ptr):
        "omp.loop_nest"(%0, %0, %0) <{loop_inclusive}> ({
        ^bb0(%arg1: i32):
          "omp.yield"() : () -> ()
        }) : (i32, i32, i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {omp.is_target_device = true} : () -> ()

"#,
        }
        accept simd_cover_8 {
            input: r#"omp.private {type = private} @_QFsimd_reductionEi_private_i32 : i32
omp.declare_reduction @add_reduction_f32 : f32 init {
^bb0(%arg0: f32):
  %0 = llvm.mlir.constant(0.000000e+00 : f32) : f32
  omp.yield(%0 : f32)
} combiner {
^bb0(%arg0: f32, %arg1: f32):
  %0 = llvm.fadd %arg0, %arg1 {fastmathFlags = #llvm.fastmath<contract>} : f32
  omp.yield(%0 : f32)
}
llvm.func @_QPsimd_reduction(%arg0: !llvm.ptr {fir.bindc_name = "a", llvm.nocapture}, %arg1: !llvm.ptr {fir.bindc_name = "sum", llvm.nocapture}) {
  %0 = llvm.mlir.constant(0.000000e+00 : f32) : f32
  %1 = llvm.mlir.constant(1 : i32) : i32
  %2 = llvm.mlir.constant(1024 : i32) : i32
  %3 = llvm.mlir.constant(1 : i64) : i64
  %4 = llvm.alloca %3 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
  llvm.store %0, %arg1 : f32, !llvm.ptr
  omp.simd private(@_QFsimd_reductionEi_private_i32 %4 -> %arg2 : !llvm.ptr) reduction(@add_reduction_f32 %arg1 -> %arg3 : !llvm.ptr) {
    omp.loop_nest (%arg4) : i32 = (%1) to (%2) inclusive step (%1) {
      llvm.store %arg4, %arg2 : i32, !llvm.ptr
      %5 = llvm.load %arg3 : !llvm.ptr -> f32
      %6 = llvm.load %arg2 : !llvm.ptr -> i32
      %7 = llvm.sext %6 : i32 to i64
      %8 = llvm.sub %7, %3 overflow<nsw> : i64
      %9 = llvm.getelementptr %arg0[%8] : (!llvm.ptr, i64) -> !llvm.ptr, f32
      %10 = llvm.load %9 : !llvm.ptr -> f32
      %11 = llvm.fadd %5, %10 {fastmathFlags = #llvm.fastmath<contract>} : f32
      llvm.store %11, %arg3 : f32, !llvm.ptr
      omp.yield
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  omp.private {type = private} @_QFsimd_reductionEi_private_i32 : i32
  omp.declare_reduction @add_reduction_f32 : f32 init {
  ^bb0(%arg0: f32):
    %0 = llvm.mlir.constant(0.000000e+00 : f32) : f32
    omp.yield(%0 : f32)
  } combiner {
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = llvm.fadd %arg0, %arg1 {fastmathFlags = #llvm.fastmath<contract>} : f32
    omp.yield(%0 : f32)
  }
  llvm.func @_QPsimd_reduction(%arg0: !llvm.ptr {fir.bindc_name = "a", llvm.nocapture}, %arg1: !llvm.ptr {fir.bindc_name = "sum", llvm.nocapture}) {
    %0 = llvm.mlir.constant(0.000000e+00 : f32) : f32
    %1 = llvm.mlir.constant(1 : i32) : i32
    %2 = llvm.mlir.constant(1024 : i32) : i32
    %3 = llvm.mlir.constant(1 : i64) : i64
    %4 = llvm.alloca %3 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
    llvm.store %0, %arg1 : f32, !llvm.ptr
    omp.simd private(@_QFsimd_reductionEi_private_i32 %4 -> %arg2 : !llvm.ptr) reduction(@add_reduction_f32 %arg1 -> %arg3 : !llvm.ptr) {
      omp.loop_nest (%arg4) : i32 = (%1) to (%2) inclusive step (%1) {
        llvm.store %arg4, %arg2 : i32, !llvm.ptr
        %5 = llvm.load %arg3 : !llvm.ptr -> f32
        %6 = llvm.load %arg2 : !llvm.ptr -> i32
        %7 = llvm.sext %6 : i32 to i64
        %8 = llvm.sub %7, %3 overflow<nsw> : i64
        %9 = llvm.getelementptr %arg0[%8] : (!llvm.ptr, i64) -> !llvm.ptr, f32
        %10 = llvm.load %9 : !llvm.ptr -> f32
        %11 = llvm.fadd %5, %10 {fastmathFlags = #llvm.fastmath<contract>} : f32
        llvm.store %11, %arg3 : f32, !llvm.ptr
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFsimd_reductionEi_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "omp.declare_reduction"() <{sym_name = "add_reduction_f32", type = f32}> ({
  }, {
  ^bb0(%arg7: f32):
    %13 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "omp.yield"(%13) : (f32) -> ()
  }, {
  ^bb0(%arg5: f32, %arg6: f32):
    %12 = "llvm.fadd"(%arg5, %arg6) <{fastmathFlags = #llvm.fastmath<contract>}> : (f32, f32) -> f32
    "omp.yield"(%12) : (f32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "a", llvm.nocapture}, {fir.bindc_name = "sum", llvm.nocapture}], function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPsimd_reduction", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = 1024 : i32}> : () -> i32
    %3 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %4 = "llvm.alloca"(%3) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    "llvm.store"(%0, %arg1) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
    "omp.simd"(%4, %arg1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 1>, private_syms = [@_QFsimd_reductionEi_private_i32], reduction_byref = array<i1: false>, reduction_syms = [@add_reduction_f32]}> ({
    ^bb0(%arg2: !llvm.ptr, %arg3: !llvm.ptr):
      "omp.loop_nest"(%1, %2, %1) <{loop_inclusive}> ({
      ^bb0(%arg4: i32):
        "llvm.store"(%arg4, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
        %5 = "llvm.load"(%arg3) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
        %6 = "llvm.load"(%arg2) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
        %7 = "llvm.sext"(%6) : (i32) -> i64
        %8 = "llvm.sub"(%7, %3) <{overflowFlags = 1 : i32}> : (i64, i64) -> i64
        %9 = "llvm.getelementptr"(%arg0, %8) <{elem_type = f32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
        %10 = "llvm.load"(%9) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
        %11 = "llvm.fadd"(%5, %10) <{fastmathFlags = #llvm.fastmath<contract>}> : (f32, f32) -> f32
        "llvm.store"(%11, %arg3) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept simd_cover_9 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "simd_linear", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: !llvm.ptr):
    "omp.simd"(%arg3, %arg2) <{linear_modifiers = [unit], linear_var_types = [i32], operandSegmentSizes = array<i32: 0, 0, 1, 1, 0, 0, 0>, private_needs_barrier = unit}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @simd_linear(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: !llvm.ptr) {
    omp.simd linear(%arg3 : !llvm.ptr = %arg2 : i32) {
      omp.loop_nest (%arg4) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    } {linear_var_types = [i32]}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "simd_linear", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: !llvm.ptr):
    "omp.simd"(%arg3, %arg2) <{linear_modifiers = [unit], linear_var_types = [i32], operandSegmentSizes = array<i32: 0, 0, 1, 1, 0, 0, 0>, private_needs_barrier}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept simd_cover_10 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "simd_linear", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: !llvm.ptr):
    "omp.simd"(%arg3, %arg2) <{linear_modifiers = [unit], linear_var_types = [i32], operandSegmentSizes = array<i32: 0, 0, 1, 1, 0, 0, 0>, reduction_mod = #omp<reduction_modifier(task)>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @simd_linear(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: !llvm.ptr) {
    omp.simd linear(%arg3 : !llvm.ptr = %arg2 : i32) {
      omp.loop_nest (%arg4) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    } {linear_var_types = [i32]}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "simd_linear", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: !llvm.ptr):
    "omp.simd"(%arg3, %arg2) <{linear_modifiers = [unit], linear_var_types = [i32], operandSegmentSizes = array<i32: 0, 0, 1, 1, 0, 0, 0>, reduction_mod = #omp<reduction_modifier(task)>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
