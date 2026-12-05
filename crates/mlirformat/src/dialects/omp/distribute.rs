#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.distribute`: distribute construct
///
/// The distribute construct specifies that the iterations of one or more loops
/// (optionally specified using collapse clause) will be executed by the
/// initial teams in the context of their implicit tasks. The loops that the
/// distribute op is associated with starts with the outermost loop enclosed by
/// the distribute op region and going down the loop nest toward the innermost
/// loop. The iterations are distributed across the initial threads of all
/// initial teams that execute the teams region to which the distribute region
/// binds.
///
/// The distribute loop construct specifies that the iterations of the loop(s)
/// will be executed in parallel by threads in the current context. These
/// iterations are spread across threads that already exist in the enclosing
/// region.
///
/// The body region can only contain a single block which must contain a single
/// operation. This operation must be another compatible loop wrapper or an
/// `omp.loop_nest`.
///
/// ```mlir
/// omp.distribute <clauses> {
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
/// The `allocator_vars` and `allocate_vars` parameters are a variadic list of
/// values that specify the memory allocator to be used to obtain storage for
/// private values.
///
/// The `dist_schedule_static` attribute specifies the schedule for this loop,
/// determining how the loop is distributed across the various teams. The
/// optional `dist_schedule_chunk_size` associated with this determines further
/// controls this distribution.
///
/// The optional `order` attribute specifies which order the iterations of the
/// associated loops are executed in. Currently the only option for this
/// attribute is "concurrent".
///
#[mlir::op(
    "omp.distribute",
    custom,
    verifier,
    traits(
        AttrSizedOperandSegments,
        HasRecursiveMemoryEffects,
        NoTerminator,
        SingleBlock
    ),
    ods(
        "dist_schedule_static" = C::Unit,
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
        "private_needs_barrier" = C::Unit
    ),
    types(
        "allocate_vars" = Tp::Not(&Tp::Token),
        "allocator_vars" = Tp::Not(&Tp::Token),
        "dist_schedule_chunk_size" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "private_vars" = Tp::Not(&Tp::Token)
    )
)]
pub struct DistributeOp<'a> {
    #[slot(allocate_vars_ty)]
    pub allocate_vars: Vec<ValueId>,
    #[slot(allocator_vars_ty)]
    pub allocator_vars: Vec<ValueId>,
    #[slot(dist_schedule_chunk_size_ty)]
    pub dist_schedule_chunk_size: Vec<ValueId>,
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    pub dist_schedule_static: bool,
    #[attr(dialect = "omp<orderkind")]
    pub order: Option<Attribute<'a>>,
    #[attr(dialect = "omp<order_mod")]
    pub order_mod: Option<Attribute<'a>>,
    pub private_syms: Option<Attribute<'a>>,
    pub private_needs_barrier: bool,
    pub region: RegionId,
    pub allocate_vars_ty: Vec<Type<'a>>,
    pub allocator_vars_ty: Vec<Type<'a>>,
    pub dist_schedule_chunk_size_ty: Vec<Type<'a>>,
    pub private_vars_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for DistributeOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::block_args(ssa, op, &["private_vars"])?;
            Ok(())
        })?;
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::allocate(ssa, op)?;
            Ok(())
        })
    }
}

impl<'a> crate::Parse<'a> for DistributeOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let (allocate_vars, allocate_vars_ty) = r.take("allocate_vars");
        let (allocator_vars, allocator_vars_ty) = r.take("allocator_vars");
        let (dist_schedule_chunk_size, dist_schedule_chunk_size_ty) = r.take("dist_schedule_chunk_size");
        let (private_vars, private_vars_ty) = r.take("private_vars");
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.distribute` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = DistributeOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = DistributeOpParts { allocate_vars, allocator_vars, dist_schedule_chunk_size, private_vars, region, allocate_vars_ty, allocator_vars_ty, dist_schedule_chunk_size_ty, private_vars_ty };
        Ok((op, DistributeOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for DistributeOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = DistributeOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("allocate_vars", &parts.allocate_vars[..]), ("allocator_vars", &parts.allocator_vars[..]), ("dist_schedule_chunk_size", &parts.dist_schedule_chunk_size[..]), ("private_vars", &parts.private_vars[..])]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept distribute_accept_0 {
            input: r#"llvm.func @distribute_dist_schedule(%lb : i32, %ub : i32, %step : i32, %x : i32) {
  omp.distribute dist_schedule_static {
    omp.loop_nest (%iv) : i32 = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @distribute_dist_schedule(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) {
    omp.distribute dist_schedule_static {
      omp.loop_nest (%arg4) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "distribute_dist_schedule", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32):
    "omp.distribute"() <{dist_schedule_static, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept distribute_accept_1 {
            input: r#"func.func @omp_distribute(%arg0 : index) -> () {
  omp.distribute dist_schedule_static dist_schedule_chunk_size(%arg0 : index) {
    omp.loop_nest (%iv) : index = (%arg0) to (%arg0) step (%arg0) {
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_distribute(%arg0: index) {
    omp.distribute dist_schedule_static dist_schedule_chunk_size(%arg0 : index) {
      omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_distribute"}> ({
  ^bb0(%arg0: index):
    "omp.distribute"(%arg0) <{dist_schedule_static, operandSegmentSizes = array<i32: 0, 0, 1, 0>}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept distribute_accept_2 {
            input: r#"llvm.func @distribute() {
  %0 = llvm.mlir.constant(42 : index) : i64
  %1 = llvm.mlir.constant(10 : index) : i64
  %2 = llvm.mlir.constant(1 : index) : i64
  omp.distribute {
    omp.loop_nest (%arg1) : i64 = (%1) to (%0) step (%2) {
      omp.yield
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @distribute() {
    %0 = llvm.mlir.constant(42 : index) : i64
    %1 = llvm.mlir.constant(10 : index) : i64
    %2 = llvm.mlir.constant(1 : index) : i64
    omp.distribute {
      omp.loop_nest (%arg0) : i64 = (%1) to (%0) step (%2) {
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "distribute", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 42 : index}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 10 : index}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%1, %0, %2) ({
      ^bb0(%arg0: i64):
        "omp.yield"() : () -> ()
      }) : (i64, i64, i64) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept distribute_cover_0 {
            input: r#"omp.private {type = private} @_QFEi_private_i32 : i32
omp.private {type = private} @_QFEpriv_val_dist_private_f32 : f32
llvm.func @_QQmain() {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x f32 {bindc_name = "priv_val_dist"} : (i64) -> !llvm.ptr
  %3 = llvm.alloca %0 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
  %4 = llvm.mlir.constant(3.140000e+00 : f32) : f32
  %5 = llvm.mlir.constant(1000 : i32) : i32
  %6 = llvm.mlir.constant(1 : i32) : i32

  omp.teams {
    omp.distribute private(@_QFEpriv_val_dist_private_f32 %1 -> %arg0, @_QFEi_private_i32 %3 -> %arg1 : !llvm.ptr, !llvm.ptr) {
      omp.loop_nest (%arg2) : i32 = (%6) to (%5) inclusive step (%6) {
        llvm.store %arg2, %arg1 : i32, !llvm.ptr
        llvm.store %4, %arg0 : f32, !llvm.ptr
        omp.yield
      }
    }
    omp.terminator
  }

  llvm.return
}
"#,
            custom: r#"module {
  omp.private {type = private} @_QFEi_private_i32 : i32
  omp.private {type = private} @_QFEpriv_val_dist_private_f32 : f32
  llvm.func @_QQmain() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x f32 {bindc_name = "priv_val_dist"} : (i64) -> !llvm.ptr
    %2 = llvm.alloca %0 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
    %3 = llvm.mlir.constant(3.140000e+00 : f32) : f32
    %4 = llvm.mlir.constant(1000 : i32) : i32
    %5 = llvm.mlir.constant(1 : i32) : i32
    omp.teams {
      omp.distribute private(@_QFEpriv_val_dist_private_f32 %1 -> %arg0, @_QFEi_private_i32 %2 -> %arg1 : !llvm.ptr, !llvm.ptr) {
        omp.loop_nest (%arg2) : i32 = (%5) to (%4) inclusive step (%5) {
          llvm.store %arg2, %arg1 : i32, !llvm.ptr
          llvm.store %3, %arg0 : f32, !llvm.ptr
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
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFEi_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFEpriv_val_dist_private_f32", type = f32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QQmain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = f32}> {bindc_name = "priv_val_dist"} : (i64) -> !llvm.ptr
    %2 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    %3 = "llvm.mlir.constant"() <{value = 3.140000e+00 : f32}> : () -> f32
    %4 = "llvm.mlir.constant"() <{value = 1000 : i32}> : () -> i32
    %5 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.distribute"(%1, %2) <{operandSegmentSizes = array<i32: 0, 0, 0, 2>, private_syms = [@_QFEpriv_val_dist_private_f32, @_QFEi_private_i32]}> ({
      ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
        "omp.loop_nest"(%5, %4, %5) <{loop_inclusive}> ({
        ^bb0(%arg2: i32):
          "llvm.store"(%arg2, %arg1) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
          "llvm.store"(%3, %arg0) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
          "omp.yield"() : () -> ()
        }) : (i32, i32, i32) -> ()
      }) : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept distribute_cover_1 {
            input: r#"func.func @omp_distribute(%chunk_size : i32, %data_var : memref<i32>, %arg0 : i32) -> () {
  "omp.distribute" () ({
    "omp.loop_nest" (%arg0, %arg0, %arg0) ({
    ^bb0(%iv: i32):
      "omp.yield"() : () -> ()
    }) : (i32, i32, i32) -> ()
  }) {} : () -> ()
  omp.distribute {
    omp.loop_nest (%iv) : i32 = (%arg0) to (%arg0) step (%arg0) {
      omp.yield
    }
  }
  omp.distribute dist_schedule_static {
    omp.loop_nest (%iv) : i32 = (%arg0) to (%arg0) step (%arg0) {
      omp.yield
    }
  }
  omp.distribute dist_schedule_static dist_schedule_chunk_size(%chunk_size : i32) {
    omp.loop_nest (%iv) : i32 = (%arg0) to (%arg0) step (%arg0) {
      omp.yield
    }
  }
  omp.distribute order(concurrent) {
    omp.loop_nest (%iv) : i32 = (%arg0) to (%arg0) step (%arg0) {
      omp.yield
    }
  }
  omp.distribute order(reproducible:concurrent) {
    omp.loop_nest (%iv) : i32 = (%arg0) to (%arg0) step (%arg0) {
      omp.yield
    }
  }
  omp.distribute order(unconstrained:concurrent) {
    omp.loop_nest (%iv) : i32 = (%arg0) to (%arg0) step (%arg0) {
      omp.yield
    }
  }
  omp.distribute allocate(%data_var : memref<i32> -> %data_var : memref<i32>) {
    omp.loop_nest (%iv) : i32 = (%arg0) to (%arg0) step (%arg0) {
      omp.yield
    }
  }
  omp.distribute {
    omp.simd {
      omp.loop_nest (%iv) : i32 = (%arg0) to (%arg0) step (%arg0) {
        omp.yield
      }
    } {omp.composite}
  } {omp.composite}
  return
}
"#,
            custom: r#"module {
  func.func @omp_distribute(%arg0: i32, %arg1: memref<i32>, %arg2: i32) {
    omp.distribute {
      omp.loop_nest (%arg3) : i32 = (%arg2) to (%arg2) step (%arg2) {
        omp.yield
      }
    }
    omp.distribute {
      omp.loop_nest (%arg3) : i32 = (%arg2) to (%arg2) step (%arg2) {
        omp.yield
      }
    }
    omp.distribute dist_schedule_static {
      omp.loop_nest (%arg3) : i32 = (%arg2) to (%arg2) step (%arg2) {
        omp.yield
      }
    }
    omp.distribute dist_schedule_static dist_schedule_chunk_size(%arg0 : i32) {
      omp.loop_nest (%arg3) : i32 = (%arg2) to (%arg2) step (%arg2) {
        omp.yield
      }
    }
    omp.distribute order(concurrent) {
      omp.loop_nest (%arg3) : i32 = (%arg2) to (%arg2) step (%arg2) {
        omp.yield
      }
    }
    omp.distribute order(reproducible:concurrent) {
      omp.loop_nest (%arg3) : i32 = (%arg2) to (%arg2) step (%arg2) {
        omp.yield
      }
    }
    omp.distribute order(unconstrained:concurrent) {
      omp.loop_nest (%arg3) : i32 = (%arg2) to (%arg2) step (%arg2) {
        omp.yield
      }
    }
    omp.distribute allocate(%arg1 : memref<i32> -> %arg1 : memref<i32>) {
      omp.loop_nest (%arg3) : i32 = (%arg2) to (%arg2) step (%arg2) {
        omp.yield
      }
    }
    omp.distribute {
      omp.simd {
        omp.loop_nest (%arg3) : i32 = (%arg2) to (%arg2) step (%arg2) {
          omp.yield
        }
      } {omp.composite}
    } {omp.composite}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, memref<i32>, i32) -> (), sym_name = "omp_distribute"}> ({
  ^bb0(%arg0: i32, %arg1: memref<i32>, %arg2: i32):
    "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg2, %arg2, %arg2) ({
      ^bb0(%arg11: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg2, %arg2, %arg2) ({
      ^bb0(%arg10: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "omp.distribute"() <{dist_schedule_static, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg2, %arg2, %arg2) ({
      ^bb0(%arg9: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "omp.distribute"(%arg0) <{dist_schedule_static, operandSegmentSizes = array<i32: 0, 0, 1, 0>}> ({
      "omp.loop_nest"(%arg2, %arg2, %arg2) ({
      ^bb0(%arg8: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (i32) -> ()
    "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, order = #omp<orderkind concurrent>}> ({
      "omp.loop_nest"(%arg2, %arg2, %arg2) ({
      ^bb0(%arg7: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, order = #omp<orderkind concurrent>, order_mod = #omp<order_mod reproducible>}> ({
      "omp.loop_nest"(%arg2, %arg2, %arg2) ({
      ^bb0(%arg6: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, order = #omp<orderkind concurrent>, order_mod = #omp<order_mod unconstrained>}> ({
      "omp.loop_nest"(%arg2, %arg2, %arg2) ({
      ^bb0(%arg5: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "omp.distribute"(%arg1, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>}> ({
      "omp.loop_nest"(%arg2, %arg2, %arg2) ({
      ^bb0(%arg4: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (memref<i32>, memref<i32>) -> ()
    "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.simd"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>}> ({
        "omp.loop_nest"(%arg2, %arg2, %arg2) ({
        ^bb0(%arg3: i32):
          "omp.yield"() : () -> ()
        }) : (i32, i32, i32) -> ()
      }) {omp.composite} : () -> ()
    }) {omp.composite} : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept distribute_cover_2 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "distribute_dist_schedule", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32):
    "omp.distribute"() <{dist_schedule_static, operandSegmentSizes = array<i32: 0, 0, 0, 0>, private_needs_barrier = unit}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @distribute_dist_schedule(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) {
    omp.distribute dist_schedule_static {
      omp.loop_nest (%arg4) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "distribute_dist_schedule", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32):
    "omp.distribute"() <{dist_schedule_static, operandSegmentSizes = array<i32: 0, 0, 0, 0>, private_needs_barrier}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
