#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

// ---- from acc_ops.rs ----

/// `acc.compute_region stream(%s : t) launch(%a = %w) ins(%b = %x) : (tx) -> (r) { .. } {origin = ..}`:
/// the entry block's arguments the launch and input arguments; the op's attributes, its own
/// among them, after the region
#[mlir::op(
    "acc.compute_region",
    custom,
    results(results),
    traits(
        AffineScope,
        AttrSizedOperandSegments,
        HasRecursiveMemoryEffects,
        IsIsolatedFromAbove,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::acc::YieldOp
    ),
    ods(
        "origin" = C::Str,
        "kernel_func_name" = C::FlatSymbolRef,
        "kernel_module_name" = C::FlatSymbolRef
    ),
    types(
        "launchArgs" = Tp::Index,
        "inputArgs" = Tp::Not(&Tp::Token),
        "results" = Tp::Not(&Tp::Token)
    )
)]
pub struct ComputeRegionOp<'a> {
    #[slot(launch_args_ty, name = "launchArgs")]
    pub launch_args: Vec<ValueId>,
    #[slot(input_args_ty, name = "inputArgs")]
    pub input_args: Vec<ValueId>,
    #[slot(stream_ty)]
    pub stream: Vec<ValueId>,
    pub origin: Attribute<'a>,
    pub kernel_func_name: Option<Attribute<'a>>,
    pub kernel_module_name: Option<Attribute<'a>>,
    pub region: RegionId,
    #[dtype(is = index)]
    pub launch_args_ty: Type<'a>,
    pub input_args_ty: Vec<Type<'a>>,
    pub stream_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for ComputeRegionOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let (nl, ni) = (self.launch_args.len(), self.input_args.len());
        let args = p.entry_args(self.region);
        let Some(args) = args.filter(|a| a.len() == nl + ni && self.input_args_ty.len() == ni) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        if let (Some(s), Some(t)) = (self.stream.first(), self.stream_ty.first()) {
            p.write_str(" stream(")?;
            p.value(*s)?;
            write!(p, " : {t})")?;
        }
        let bind = |p: &mut Printer<'_, '_, 'a, O>, args: &[crate::BlockArg<'_>], vs: &[ValueId]| -> fmt::Result {
            for (i, (a, v)) in args.iter().zip(vs).enumerate() {
                if i > 0 {
                    p.write_str(", ")?;
                }
                p.value(a.value)?;
                p.write_str(" = ")?;
                p.value(*v)?;
            }
            Ok(())
        };
        if nl > 0 {
            p.write_str(" launch(")?;
            bind(p, &args[..nl], &self.launch_args)?;
            p.write_char(')')?;
        }
        if ni > 0 {
            p.write_str(" ins(")?;
            bind(p, &args[nl..], &self.input_args)?;
            write!(p, ") : ({})", Sep(&self.input_args_ty, ", "))?;
        }
        match self.results.as_slice() {
            [] => {}
            [t] if !matches!(t, Type::Function(_)) => write!(p, " -> {t}")?,
            ts => write!(p, " -> ({})", Sep(ts, ", "))?,
        }
        p.write_char(' ')?;
        p.region(self.region, false)?;
        let mut all = alloc::vec![NamedAttr::of("origin", self.origin.clone())];
        for (name, a) in [("kernel_func_name", &self.kernel_func_name), ("kernel_module_name", &self.kernel_module_name)] {
            if let Some(a) = a {
                all.push(NamedAttr::of(name, a.clone()));
            }
        }
        all.extend(self.attrs.iter().cloned());
        all.sort_by(|a, b| a.name.cmp(&b.name));
        p.attr_dict("", &all, &[])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for ComputeRegionOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for ComputeRegionOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let (mut stream, mut stream_ty) = (Vec::new(), Vec::new());
        if p.eat_kw("stream") {
            p.expect("(")?;
            stream.push(p.value()?);
            p.expect(":")?;
            stream_ty.push(p.ty()?);
            p.expect(")")?;
        }
        let (launch_names, launch_args) = if p.eat_kw("launch") { p.bindings()? } else { (Vec::new(), Vec::new()) };
        let (input_names, input_args, input_args_ty) = if p.eat_kw("ins") {
            let (names, values) = p.bindings()?;
            p.expect(":")?;
            p.expect("(")?;
            let types = p.list(")", Parser::ty)?;
            (names, values, types)
        } else {
            (Vec::new(), Vec::new(), Vec::new())
        };
        if input_args_ty.len() != input_args.len() {
            return p.err("a type for each input argument");
        }
        let results = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        let mut args = Vec::new();
        for name in launch_names {
            args.push((Str::from(name), Type::Index, None));
        }
        for (name, t) in input_names.into_iter().zip(&input_args_ty) {
            args.push((Str::from(name), t.clone(), None));
        }
        let region = p.region_with_entry(args)?;
        p.close_region(region, "acc.yield")?;
        let mut attrs = p.opt_dict()?;
        let mut take = |name: &str| attrs.iter().position(|a| a.name == name).and_then(|i| attrs.remove(i).value);
        let Some(origin) = take("origin") else { return p.err("`acc.compute_region` needs `origin`") };
        let (kernel_func_name, kernel_module_name) = (take("kernel_func_name"), take("kernel_module_name"));
        let (__launch_args, __input_args, __stream, __origin, __kernel_func_name, __kernel_module_name, __region, __launch_args_ty, __input_args_ty, __stream_ty, __results, __attrs, __loc,) = (launch_args, input_args, stream, origin, kernel_func_name, kernel_module_name, region, Type::Index, input_args_ty, stream_ty, results, attrs, p.opt_loc()?,);
        let op = ComputeRegionOp { origin: __origin, kernel_func_name: __kernel_func_name, kernel_module_name: __kernel_module_name, ..Default::default() };
        let state = ComputeRegionOp::state(ComputeRegionOpParts { launch_args: __launch_args, input_args: __input_args, stream: __stream, region: __region, launch_args_ty: __launch_args_ty, input_args_ty: __input_args_ty, stream_ty: __stream_ty, results: __results }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept compute_region_accept_0 {
            input: r#"func.func @compute_region_empty() {
  acc.compute_region {
  } {origin = "acc.parallel"}
  return
}
"#,
            custom: r#"module {
  func.func @compute_region_empty() {
    acc.compute_region {
      acc.yield
    } {origin = "acc.parallel"}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "compute_region_empty"}> ({
    "acc.compute_region"() <{operandSegmentSizes = array<i32: 0, 0, 0>, origin = "acc.parallel"}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept compute_region_accept_1 {
            input: r#"func.func @no_crash_acc_kernel_environment(%data: memref<8xi32>) {
  acc.kernel_environment {
    acc.compute_region {
      acc.yield
    } {origin = "acc.parallel"}
  }
  return
}
"#,
            custom: r#"module {
  func.func @no_crash_acc_kernel_environment(%arg0: memref<8xi32>) {
    acc.kernel_environment {
      acc.compute_region {
        acc.yield
      } {origin = "acc.parallel"}
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>) -> (), sym_name = "no_crash_acc_kernel_environment"}> ({
  ^bb0(%arg0: memref<8xi32>):
    "acc.kernel_environment"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "acc.compute_region"() <{operandSegmentSizes = array<i32: 0, 0, 0>, origin = "acc.parallel"}> ({
        "acc.yield"() : () -> ()
      }) : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept compute_region_accept_2 {
            input: r#"func.func @compute_region_launch_only() {
  %c32 = arith.constant 32 : index
  %w0 = acc.par_width %c32 {par_dim = #acc.par_dim<thread_x>}
  acc.compute_region launch(%arg0 = %w0) {
    acc.yield
  } {origin = "acc.parallel"}
  return
}
"#,
            custom: r#"module {
  func.func @compute_region_launch_only() {
    %c32 = arith.constant 32 : index
    %0 = acc.par_width %c32 {par_dim = #acc.par_dim<thread_x>}
    acc.compute_region launch(%arg0 = %0) {
      acc.yield
    } {origin = "acc.parallel"}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "compute_region_launch_only"}> ({
    %0 = "arith.constant"() <{value = 32 : index}> : () -> index
    %1 = "acc.par_width"(%0) <{par_dim = #acc.par_dim<thread_x>}> : (index) -> index
    "acc.compute_region"(%1) <{operandSegmentSizes = array<i32: 1, 0, 0>, origin = "acc.parallel"}> ({
    ^bb0(%arg0: index):
      "acc.yield"() : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify compute_region_reject_verify_3 {
            input: r#"%c32 = arith.constant 32 : index
acc.compute_region launch(%arg0 = %c32) {
  acc.yield
} {origin = "acc.parallel"}
"#,
            error: r#"'acc.compute_region' op launch arguments must be results of acc.par_width operations"#,
        }
        reject_verify compute_region_reject_verify_4 {
            input: r#"%c64 = arith.constant 64 : index
%w = acc.par_width %c64 {par_dim = #acc.par_dim<thread_x>}
"acc.compute_region"(%w) <{operandSegmentSizes = array<i32: 1, 0, 0>}> ({
^bb0(%arg0: index, %extra: index):
  "acc.yield"() : () -> ()
}) {origin = "acc.parallel"} : (index) -> ()
"#,
            error: r#"'acc.compute_region' op expected 1 block arguments (launch + input), got 2"#,
        }
        accept compute_region_cover_0 {
            input: r#"func.func @compute_region_with_results() -> i32 {
  %w0 = acc.par_width {par_dim = #acc.par_dim<thread_x>}
  %0 = acc.compute_region launch(%arg0 = %w0) -> i32 {
    %c0_i32 = arith.constant 0 : i32
    acc.yield %c0_i32 : i32
  } {origin = "acc.parallel"}
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @compute_region_with_results() -> i32 {
    %0 = acc.par_width {par_dim = #acc.par_dim<thread_x>}
    %1 = acc.compute_region launch(%arg0 = %0) -> i32 {
      %c0_i32 = arith.constant 0 : i32
      acc.yield %c0_i32 : i32
    } {origin = "acc.parallel"}
    return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "compute_region_with_results"}> ({
    %0 = "acc.par_width"() <{par_dim = #acc.par_dim<thread_x>}> : () -> index
    %1 = "acc.compute_region"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0>, origin = "acc.parallel"}> ({
    ^bb0(%arg0: index):
      %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      "acc.yield"(%2) : (i32) -> ()
    }) : (index) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept compute_region_cover_1 {
            input: r#"func.func @merge_duplicate_ins() -> i32 {
  %c0 = arith.constant 0 : i32
  %m = memref.alloca() : memref<i32>
  memref.store %c0, %m[] : memref<i32>
  acc.compute_region ins(%a = %m, %b = %m) : (memref<i32>, memref<i32>) {
    %c1 = arith.constant 1 : i32
    %v = memref.load %a[] : memref<i32>
    %x = arith.addi %v, %c1 : i32
    memref.store %x, %a[] : memref<i32>
    acc.yield
  } {origin = "acc.serial"}
  %r = memref.load %m[] : memref<i32>
  return %r : i32
}
"#,
            custom: r#"module {
  func.func @merge_duplicate_ins() -> i32 {
    %c0_i32 = arith.constant 0 : i32
    %alloca = memref.alloca() : memref<i32>
    memref.store %c0_i32, %alloca[] : memref<i32>
    acc.compute_region ins(%arg0 = %alloca, %arg1 = %alloca) : (memref<i32>, memref<i32>) {
      %c1_i32 = arith.constant 1 : i32
      %1 = memref.load %arg0[] : memref<i32>
      %2 = arith.addi %1, %c1_i32 : i32
      memref.store %2, %arg0[] : memref<i32>
      acc.yield
    } {origin = "acc.serial"}
    %0 = memref.load %alloca[] : memref<i32>
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "merge_duplicate_ins"}> ({
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "memref.store"(%0, %1) : (i32, memref<i32>) -> ()
    "acc.compute_region"(%1, %1) <{operandSegmentSizes = array<i32: 0, 2, 0>, origin = "acc.serial"}> ({
    ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
      %3 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %4 = "memref.load"(%arg0) : (memref<i32>) -> i32
      %5 = "arith.addi"(%4, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "memref.store"(%5, %arg0) : (i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<i32>, memref<i32>) -> ()
    %2 = "memref.load"(%1) : (memref<i32>) -> i32
    "func.return"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept compute_region_cover_2 {
            input: r#"func.func @compute_region_all_fields(%data: memref<1024xf32>,
                                     %stream: !gpu.async.token) {
  %c128 = arith.constant 128 : index
  %c8 = arith.constant 8 : index
  %copyin = acc.copyin varPtr(%data : memref<1024xf32>) -> memref<1024xf32>
  acc.kernel_environment dataOperands(%copyin : memref<1024xf32>) {
    %w0 = acc.par_width %c8 {par_dim = #acc.par_dim<block_x>}
    %w1 = acc.par_width %c128 {par_dim = #acc.par_dim<thread_x>}
    acc.compute_region stream(%stream : !gpu.async.token)
        launch(%arg0 = %w0, %arg1 = %w1)
        ins(%arg2 = %copyin) : (memref<1024xf32>) {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %c1024 = arith.constant 1024 : index
      scf.parallel (%iv) = (%c0) to (%c1024) step (%c1) {
        scf.reduce
      } {acc.par_dims = #acc<par_dims[block_x, thread_x]>}
      acc.yield
    } {kernel_func_name = @compute_kernel, kernel_module_name = @device_module, origin = "acc.parallel"}
  }
  acc.delete accPtr(%copyin : memref<1024xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @compute_region_all_fields(%arg0: memref<1024xf32>, %arg1: !gpu.async.token) {
    %c128 = arith.constant 128 : index
    %c8 = arith.constant 8 : index
    %0 = acc.copyin varPtr(%arg0 : memref<1024xf32>) -> memref<1024xf32>
    acc.kernel_environment dataOperands(%0 : memref<1024xf32>) {
      %1 = acc.par_width %c8 {par_dim = #acc.par_dim<block_x>}
      %2 = acc.par_width %c128 {par_dim = #acc.par_dim<thread_x>}
      acc.compute_region stream(%arg1 : !gpu.async.token) launch(%arg2 = %1, %arg3 = %2) ins(%arg4 = %0) : (memref<1024xf32>) {
        %c0 = arith.constant 0 : index
        %c1 = arith.constant 1 : index
        %c1024 = arith.constant 1024 : index
        scf.parallel (%arg5) = (%c0) to (%c1024) step (%c1) {
          scf.reduce 
        } {acc.par_dims = #acc<par_dims[block_x, thread_x]>}
        acc.yield
      } {kernel_func_name = @compute_kernel, kernel_module_name = @device_module, origin = "acc.parallel"}
    }
    acc.delete accPtr(%0 : memref<1024xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1024xf32>, !gpu.async.token) -> (), sym_name = "compute_region_all_fields"}> ({
  ^bb0(%arg0: memref<1024xf32>, %arg1: !gpu.async.token):
    %0 = "arith.constant"() <{value = 128 : index}> : () -> index
    %1 = "arith.constant"() <{value = 8 : index}> : () -> index
    %2 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<1024xf32>) -> memref<1024xf32>
    "acc.kernel_environment"(%2) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>}> ({
      %3 = "acc.par_width"(%1) <{par_dim = #acc.par_dim<block_x>}> : (index) -> index
      %4 = "acc.par_width"(%0) <{par_dim = #acc.par_dim<thread_x>}> : (index) -> index
      "acc.compute_region"(%3, %4, %2, %arg1) <{kernel_func_name = @compute_kernel, kernel_module_name = @device_module, operandSegmentSizes = array<i32: 2, 1, 1>, origin = "acc.parallel"}> ({
      ^bb0(%arg2: index, %arg3: index, %arg4: memref<1024xf32>):
        %5 = "arith.constant"() <{value = 0 : index}> : () -> index
        %6 = "arith.constant"() <{value = 1 : index}> : () -> index
        %7 = "arith.constant"() <{value = 1024 : index}> : () -> index
        "scf.parallel"(%5, %7, %6) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
        ^bb0(%arg5: index):
          "scf.reduce"() : () -> ()
        }) {acc.par_dims = #acc<par_dims[block_x, thread_x]>} : (index, index, index) -> ()
        "acc.yield"() : () -> ()
      }) : (index, index, memref<1024xf32>, !gpu.async.token) -> ()
    }) : (memref<1024xf32>) -> ()
    "acc.delete"(%2) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<1024xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
