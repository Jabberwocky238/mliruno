#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `gpu.warp_execute_on_lane_0(%id)[32] args(%a : t) -> (types) { ^bb0(..): .. } {attrs}`: the
/// terminator left out where nothing is yielded
#[mlir::op(
    "gpu.warp_execute_on_lane_0",
    custom,
    results(results),
    traits(
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::gpu::YieldOp
    ),
    ods("warp_size" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    types(
        "laneid" = Tp::Index,
        "args" = Tp::Not(&Tp::Token),
        "results" = Tp::Not(&Tp::Token)
    )
)]
pub struct WarpExecuteOnLane0Op<'a> {
    #[slot(laneid_ty)]
    pub laneid: ValueId,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[attr(int = "i64")]
    pub warp_size: Attribute<'a>,
    #[region(name = "warpRegion")]
    pub warp_region: RegionId,
    #[dtype(is = index)]
    pub laneid_ty: Type<'a>,
    pub args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for WarpExecuteOnLane0Op<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let Attribute::Int { lit, .. } = &self.warp_size else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char('(')?;
        p.value(self.laneid)?;
        write!(p, ")[{lit}]")?;
        if !self.args.is_empty() {
            p.write_str(" args(")?;
            p.values(&self.args, ", ")?;
            write!(p, " : {})", crate::Sep(&self.args_ty, ", "))?;
        }
        if !self.results.is_empty() {
            write!(p, " -> ({})", crate::Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        if self.results.is_empty() {
            p.region_body_with_args(self.warp_region, "gpu.yield")?;
        } else {
            p.region(self.warp_region, true)?;
        }
        p.attr_dict("", &self.attrs, &["warp_size"])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for WarpExecuteOnLane0Op<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for WarpExecuteOnLane0Op<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        p.expect("(")?;
        let laneid = p.value()?;
        p.expect(")")?;
        p.expect("[")?;
        let size: i64 = p.number()?;
        p.expect("]")?;
        let (mut args, mut args_ty) = (Vec::new(), Vec::new());
        if p.eat_kw("args") {
            p.expect("(")?;
            args = crate::op::values(p)?;
            p.expect(":")?;
            args_ty = crate::op::types(p)?;
            p.expect(")")?;
        }
        if args.len() != args_ty.len() {
            return p.err("as many types as args");
        }
        let results = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        let warp_region = p.region()?;
        p.close_region(warp_region, "gpu.yield");
        let warp_size = Attribute::of_int(size.into(), Type::int(64));
        let (__laneid, __args, __warp_size, __warp_region, __laneid_ty, __args_ty, __results, __attrs, __loc,) = (laneid, args, warp_size, warp_region, Type::Index, args_ty, results, p.opt_dict()?, p.opt_loc()?,);
        let op = WarpExecuteOnLane0Op { warp_size: __warp_size, ..Default::default() };
        let state = WarpExecuteOnLane0Op::state(p, WarpExecuteOnLane0OpParts { laneid: __laneid, args: __args, warp_region: __warp_region, laneid_ty: __laneid_ty, args_ty: __args_ty, results: __results }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept warp_execute_on_lane_0_accept_0 {
            input: r#"func.func @warp_propagate_cast(%laneid : index, %i : i32) -> (f32) {
  %r = gpu.warp_execute_on_lane_0(%laneid)[32] -> (f32) {
    %casted = arith.sitofp %i : i32 to f32
    gpu.yield %casted : f32
  }
  return %r : f32
}
"#,
            custom: r#"module {
  func.func @warp_propagate_cast(%arg0: index, %arg1: i32) -> f32 {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (f32) {
      %1 = arith.sitofp %arg1 : i32 to f32
      gpu.yield %1 : f32
    }
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, i32) -> f32, sym_name = "warp_propagate_cast"}> ({
  ^bb0(%arg0: index, %arg1: i32):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %1 = "arith.sitofp"(%arg1) : (i32) -> f32
      "gpu.yield"(%1) : (f32) -> ()
    }) : (index) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept warp_execute_on_lane_0_accept_1 {
            input: r#"func.func @warp_constant(%laneid: index) -> (vector<1xf32>) {
  %r = gpu.warp_execute_on_lane_0(%laneid)[32] -> (vector<1xf32>) {
    %cst = arith.constant dense<2.0> : vector<32xf32>
    gpu.yield %cst : vector<32xf32>
  }
  return %r : vector<1xf32>
}
"#,
            custom: r#"module {
  func.func @warp_constant(%arg0: index) -> vector<1xf32> {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (vector<1xf32>) {
      %cst = arith.constant dense<2.000000e+00> : vector<32xf32>
      gpu.yield %cst : vector<32xf32>
    }
    return %0 : vector<1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<1xf32>, sym_name = "warp_constant"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %1 = "arith.constant"() <{value = dense<2.000000e+00> : vector<32xf32>}> : () -> vector<32xf32>
      "gpu.yield"(%1) : (vector<32xf32>) -> ()
    }) : (index) -> vector<1xf32>
    "func.return"(%0) : (vector<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept warp_execute_on_lane_0_accept_2 {
            input: r#"func.func @warp_propagate_constant_mask(%laneid: index) -> vector<1xi1> {
  %r = gpu.warp_execute_on_lane_0(%laneid)[32] -> (vector<1xi1>) {
    %1 = vector.constant_mask [1] : vector<32xi1>
    gpu.yield %1 : vector<32xi1>
  }
  return %r : vector<1xi1>
}
"#,
            custom: r#"module {
  func.func @warp_propagate_constant_mask(%arg0: index) -> vector<1xi1> {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] -> (vector<1xi1>) {
      %1 = vector.constant_mask [1] : vector<32xi1>
      gpu.yield %1 : vector<32xi1>
    }
    return %0 : vector<1xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<1xi1>, sym_name = "warp_propagate_constant_mask"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %1 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 1>}> : () -> vector<32xi1>
      "gpu.yield"(%1) : (vector<32xi1>) -> ()
    }) : (index) -> vector<1xi1>
    "func.return"(%0) : (vector<1xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept warp_execute_on_lane_0_cover_0 {
            input: r#"func.func @warp_execute_on_lane_0(%laneid: index) {
  gpu.warp_execute_on_lane_0(%laneid)[32] {
  }
  return
}
"#,
            custom: r#"module {
  func.func @warp_execute_on_lane_0(%arg0: index) {
    gpu.warp_execute_on_lane_0(%arg0)[32] {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "warp_execute_on_lane_0"}> ({
  ^bb0(%arg0: index):
    "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      "gpu.yield"() : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept warp_execute_on_lane_0_cover_1 {
            input: r#"func.func @warp_propagate_operand(%laneid: index, %v0: vector<4xf32>)
  -> (vector<4xf32>) {
  %r = gpu.warp_execute_on_lane_0(%laneid)[32]
     args(%v0 : vector<4xf32>) -> (vector<4xf32>) {
     ^bb0(%arg0 : vector<128xf32>) :
    gpu.yield %arg0 : vector<128xf32>
  }
  return %r : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @warp_propagate_operand(%arg0: index, %arg1: vector<4xf32>) -> vector<4xf32> {
    %0 = gpu.warp_execute_on_lane_0(%arg0)[32] args(%arg1 : vector<4xf32>) -> (vector<4xf32>) {
    ^bb0(%arg2: vector<128xf32>):
      gpu.yield %arg2 : vector<128xf32>
    }
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, vector<4xf32>) -> vector<4xf32>, sym_name = "warp_propagate_operand"}> ({
  ^bb0(%arg0: index, %arg1: vector<4xf32>):
    %0 = "gpu.warp_execute_on_lane_0"(%arg0, %arg1) <{warp_size = 32 : i64}> ({
    ^bb0(%arg2: vector<128xf32>):
      "gpu.yield"(%arg2) : (vector<128xf32>) -> ()
    }) : (index, vector<4xf32>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
