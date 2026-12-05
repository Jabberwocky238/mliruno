#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.loop_nest`: rectangular loop nest
///
/// This operation represents a rectangular loop nest which may be collapsed
/// and/or tiled. For each rectangular loop of the nest represented by an
/// instance of this operation, lower and upper bounds, as well as a step
/// variable, must be defined. The collapse clause specifies how many loops
/// that should be collapsed (1 if no collapse is done) after any tiling is
/// performed. The tiling sizes is represented by the tile sizes clause.
///
/// The lower and upper bounds specify a half-open range: the range includes the
/// lower bound but does not include the upper bound. If the `loop_inclusive`
/// attribute is specified then the upper bound is also included.
///
/// The body region can contain any number of blocks. The region is terminated
/// by an `omp.yield` instruction without operands. The induction variables,
/// represented as entry block arguments to the loop nest operation's single
/// region, match the types of the `loop_lower_bounds`, `loop_upper_bounds` and
/// `loop_steps` arguments.
///
/// ```mlir
/// omp.loop_nest (%i1, %i2) : i32 = (%c0, %c0) to (%c10, %c10) step (%c1, %c1) collapse(2) tiles(5,5) {
///   %a = load %arrA[%i1, %i2] : memref<?x?xf32>
///   %b = load %arrB[%i1, %i2] : memref<?x?xf32>
///   %sum = arith.addf %a, %b : f32
///   store %sum, %arrC[%i1, %i2] : memref<?x?xf32>
///   omp.yield
/// }
/// ```
///
/// This is a temporary simplified definition of a loop based on existing OpenMP
/// loop operations intended to serve as a stopgap solution until the long-term
/// representation of canonical loops is defined. Specifically, this operation
/// is intended to serve as a unique source for loop information during the
/// transition to making `omp.distribute`, `omp.simd`, `omp.taskloop.wrapper` and
/// `omp.wsloop` wrapper operations. It is not intended to help with the
/// addition of support for loop transformations, non-rectangular loops and
/// non-perfectly nested loops.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "omp.loop_nest",
    custom,
    segments = "none",
    traits(HasRecursiveMemoryEffects),
    ods(
        "loop_inclusive" = C::Unit,
        "tile_sizes" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    ),
    types(
        "loop_lower_bounds" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "loop_upper_bounds" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "loop_steps" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ])
    ),
    matches("all of {loop_lower_bounds, loop_upper_bounds, loop_steps} have same type" = Same(
        What::Type,
        &[
            "loop_lower_bounds",
            "loop_upper_bounds",
            "loop_steps"
        ]
    ))
)]
pub struct LoopNestOp<'a> {
    #[slot(loop_lower_bounds_ty)]
    pub loop_lower_bounds: Vec<ValueId>,
    #[slot(loop_lower_bounds_ty)]
    pub loop_upper_bounds: Vec<ValueId>,
    #[slot(loop_lower_bounds_ty)]
    pub loop_steps: Vec<ValueId>,
    #[attr(int = "i64", default = "1", optional)]
    pub collapse_num_loops: Option<Attribute<'a>>,
    pub loop_inclusive: bool,
    #[attr(dense = "i64")]
    pub tile_sizes: Option<Attribute<'a>>,
    pub region: RegionId,
    pub loop_lower_bounds_ty: Vec<Type<'a>>,
}

/// `omp.loop_nest (%i) : i32 = (%lb) to (%ub) [inclusive] step (%st) [collapse(n)] [tiles(..)] { }`
impl<'a> crate::Parse<'a> for LoopNestOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.expect("(")?;
        let mut names = Vec::new();
        while !p.eat(")") {
            names.push(p.sigil('%')?);
            p.eat(",");
        }
        p.expect(":")?;
        let ty = p.ty()?;
        p.expect("=")?;
        p.expect("(")?;
        let lbs = p.list(")", |p| p.value())?;
        p.expect_lit("to")?;
        p.expect("(")?;
        let ubs = p.list(")", |p| p.value())?;
        let mut op = LoopNestOp::default();
        op.loop_inclusive = p.eat_kw("inclusive");
        p.expect_lit("step")?;
        p.expect("(")?;
        let steps = p.list(")", |p| p.value())?;
        if p.eat_kw("collapse") {
            p.expect("(")?;
            let n: i64 = p.number()?;
            p.expect(")")?;
            if n > 1 {
                op.collapse_num_loops = Some(Attribute::i64(n));
            }
        }
        if p.eat_kw("tiles") {
            p.expect("(")?;
            let mut tiles = Vec::new();
            while !p.eat(")") {
                let n: i64 = p.number()?;
                tiles.push(alloc::format!("{n}"));
                p.eat(",");
            }
            op.tile_sizes = Some(super::attr_of(&alloc::format!("array<i64: {}>", tiles.join(", "))));
        }
        let args = names.into_iter().map(|n| (Str::Borrowed(n), ty.clone(), None)).collect();
        let region = p.region_with_entry(args)?;
        let dict = p.opt_dict()?;
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let loop_lower_bounds_ty = lbs.iter().map(|_| ty.clone()).collect();
        let parts = LoopNestOpParts { loop_lower_bounds: lbs, loop_upper_bounds: ubs, loop_steps: steps, region, loop_lower_bounds_ty };
        Ok((op, LoopNestOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for LoopNestOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = LoopNestOp::parts(p.ssa(), op);
        let args = p.entry_args(parts.region).map(<[_]>::to_vec).unwrap_or_default();
        let n = args.len();
        if n == 0 || parts.loop_lower_bounds.len() != n || parts.loop_upper_bounds.len() != n || parts.loop_steps.len() != n {
            return p.generic(op);
        }
        let collapse = self.collapse_num_loops.as_ref().and_then(|a| i64::try_from(a.int().ok()?).ok()).filter(|c| *c > 1);
        let tiles = self.tile_sizes.as_ref().and_then(Attribute::dense_values);
        let attrs = crate::op::visible(p, op, &["loop_inclusive", "collapse_num_loops", "tile_sizes"]);
        let ty = p.ssa().value_type(args[0]).clone();
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_str(" (")?;
        p.values(&args, ", ")?;
        write!(p, ") : {ty} = (")?;
        p.values(&parts.loop_lower_bounds, ", ")?;
        p.write_str(") to (")?;
        p.values(&parts.loop_upper_bounds, ", ")?;
        p.write_str(") ")?;
        if self.loop_inclusive {
            p.write_str("inclusive ")?;
        }
        p.write_str("step (")?;
        p.values(&parts.loop_steps, ", ")?;
        p.write_str(") ")?;
        if let Some(c) = collapse {
            write!(p, "collapse({c}) ")?;
        }
        if let Some(t) = &tiles {
            write!(p, "tiles({}) ", t.iter().map(|x| alloc::format!("{x}")).collect::<Vec<_>>().join(", "))?;
        }
        p.region(parts.region, false)?;
        p.attr_dict("", &attrs, &[])?;
        p.loc(&None)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept loop_nest_accept_0 {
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
        accept loop_nest_accept_1 {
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
        accept loop_nest_accept_2 {
            input: r#"func.func @omp_ordered(%arg0 : index) -> () {
  omp.wsloop ordered(1) {
    omp.loop_nest (%iv) : index = (%arg0) to (%arg0) step (%arg0) {
      omp.ordered depend_vec(%arg0 : index) {doacross_num_loops = 1 : i64}
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_ordered(%arg0: index) {
    omp.wsloop ordered(1) {
      omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
        omp.ordered depend_vec(%arg0 : index) {doacross_num_loops = 1 : i64}
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_nest_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "distribute_dist_schedule", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32):
    "omp.distribute"() <{dist_schedule_static, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) <{loop_inclusive = unit}> ({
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
      omp.loop_nest (%arg4) : i32 = (%arg0) to (%arg1) inclusive step (%arg2) {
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
      "omp.loop_nest"(%arg0, %arg1, %arg2) <{loop_inclusive}> ({
      ^bb0(%arg4: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_nest_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "distribute_dist_schedule", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32):
    "omp.distribute"() <{dist_schedule_static, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) <{tile_sizes = array<i64: 0>}> ({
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
      omp.loop_nest (%arg4) : i32 = (%arg0) to (%arg1) step (%arg2) tiles(0) {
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
      "omp.loop_nest"(%arg0, %arg1, %arg2) <{tile_sizes = array<i64: 0>}> ({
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
