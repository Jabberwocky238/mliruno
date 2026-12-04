#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from acc_ops.rs ----

/// `acc.compute_region stream(%s : t) launch(%a = %w) ins(%b = %x) : (tx) -> (r) { .. } {origin = ..}`:
/// the entry block's arguments the launch and input arguments; the op's attributes, its own
/// among them, after the region
#[mlir::op("acc.compute_region", custom, results(results), traits(AffineScope, AttrSizedOperandSegments, HasRecursiveMemoryEffects, IsIsolatedFromAbove, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::acc::YieldOp), ods("origin" = C::Str, "kernel_func_name" = C::FlatSymbolRef, "kernel_module_name" = C::FlatSymbolRef))]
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

impl Print for ComputeRegionOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (nl, ni) = (self.launch_args.len(), self.input_args.len());
        let args = p.entry_args(self.region);
        let Some(args) = args.filter(|a| a.len() == nl + ni && self.input_args_ty.len() == ni) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        if let (Some(s), Some(t)) = (self.stream.first(), self.stream_ty.first()) {
            p.write_str(" stream(")?;
            p.value(*s)?;
            write!(p, " : {t})")?;
        }
        let bind = |p: &mut Printer<'_, '_>, args: &[crate::BlockArg<'_>], vs: &[ValueId]| -> fmt::Result {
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

impl Parse for ComputeRegionOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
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
        let region = p.region()?;
        p.close_region(region, "acc.yield");
        let mut args = Vec::new();
        for name in launch_names {
            args.push(p.new_arg(name, Type::Index, None));
        }
        for (name, t) in input_names.into_iter().zip(&input_args_ty) {
            args.push(p.new_arg(name, t.clone(), None));
        }
        p.set_entry_args(region, args);
        let mut attrs = p.opt_dict()?;
        let mut take = |name: &str| attrs.iter().position(|a| a.name == name).and_then(|i| attrs.remove(i).value);
        let Some(origin) = take("origin") else { return p.err("`acc.compute_region` needs `origin`") };
        let (kernel_func_name, kernel_module_name) = (take("kernel_func_name"), take("kernel_module_name"));
        let op = ComputeRegionOp {
            launch_args,
            input_args,
            stream,
            origin,
            kernel_func_name,
            kernel_module_name,
            region,
            launch_args_ty: Type::Index,
            input_args_ty,
            stream_ty,
            results,
            attrs,
            loc: p.opt_loc()?,
        };
        Self::owned(op, p)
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
    }
}
