//! The acc ops of a custom form of MLIR's C++ (`OpenACCCG.cpp`)

use crate::common::{Attribute, NamedAttr, Op, Parse, Print, Type};
use crate::mlir;
use crate::parser::{Parser, R};
use crate::printer::{Printer, Sep};
use crate::{RegionId, ValueId};
use alloc::vec::Vec;
use core::fmt::{self, Write};

/// `acc.compute_region stream(%s : t) launch(%a = %w) ins(%b = %x) : (tx) -> (r) { .. } {origin = ..}`:
/// the entry block's arguments the launch and input arguments; the op's attributes, its own
/// among them, after the region
#[mlir::op("acc.compute_region", custom, results(results), traits(AffineScope, AttrSizedOperandSegments, HasRecursiveMemoryEffects, IsIsolatedFromAbove, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::acc::YieldOp))]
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
