use super::*;

use mlircontext::{Attr, AttrData, Context, TypeTrait};

use super::common::parse_func_keywords;
use crate::ir::Args;
use crate::{Cases, Const};

/// `llvm.func linkage? visibility? unnamed_addr? cconv? @name(args, ...?) -> res? vscale_range(a, b)? comdat(@c)? attributes {..}? body?`。
/// 手写，照 MLIR `LLVMFuncOp::parse` / `print`：函数类型存成 `!llvm.func<ret (args)>`，没有结果时为 `void`。
#[mlir::op(
    "llvm.func",
    traits(AffineScope, AutomaticAllocationScope, IsIsolatedFromAbove, StrAttr(sym_name), StrAttr(sym_visibility), StrAttr(garbage_collector), ArrayAttr(passthrough), StrAttr(section), I64Attr(alignment), StrAttr(target_cpu), StrAttr(tune_cpu), StrAttr(reciprocal_estimates), StrAttr(prefer_vector_width), BoolAttr(no_signed_zeros_fp_math), StrAttr(fp_contract), StrAttr(instrument_function_entry), StrAttr(instrument_function_exit), StrAttr(modular_format), ArrayAttr(nobuiltins), DenseI32ArrayAttr(allocsize), StrAttr(zero_call_used_regs), DenseI32ArrayAttr(work_group_size_hint), DenseI32ArrayAttr(reqd_work_group_size), I32Attr(intel_reqd_sub_group_size), BoolAttr(use_sample_profile)),
    verify(Func(linkage, no_inline, always_inline, optimize_none))
)]
pub struct LLVMFuncOp {
    pub sym_name: Attr,
    pub sym_visibility: Option<Attr>,
    pub function_type: Attr,
    #[attr(default = "external")]
    pub linkage: Option<Linkage>,
    pub dso_local: bool,
    #[name = "CConv"]
    #[attr(default = "ccc")]
    pub c_conv: Option<CConv>,
    pub comdat: Option<Attr>,
    pub convergent: bool,
    pub personality: Option<Attr>,
    #[name = "garbageCollector"]
    pub garbage_collector: Option<Attr>,
    pub passthrough: Option<Attr>,
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
    pub function_entry_count: Option<FunctionEntryCount>,
    pub memory_effects: Option<MemoryEffects>,
    #[attr(default = "0")]
    pub visibility_: Option<Visibility>,
    pub arm_streaming: bool,
    pub arm_locally_streaming: bool,
    pub arm_streaming_compatible: bool,
    pub arm_new_za: bool,
    pub arm_in_za: bool,
    pub arm_out_za: bool,
    pub arm_inout_za: bool,
    pub arm_preserves_za: bool,
    pub section: Option<Attr>,
    pub unnamed_addr: Option<UnnamedAddr>,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
    pub vscale_range: Option<VScaleRange>,
    pub frame_pointer: Option<FramePointerKind>,
    pub target_cpu: Option<Attr>,
    pub tune_cpu: Option<Attr>,
    pub reciprocal_estimates: Option<Attr>,
    pub prefer_vector_width: Option<Attr>,
    pub target_features: Option<TargetFeatures>,
    pub no_signed_zeros_fp_math: Option<Attr>,
    pub denormal_fpenv: Option<DenormalFPEnv>,
    pub fp_contract: Option<Attr>,
    pub instrument_function_entry: Option<Attr>,
    pub instrument_function_exit: Option<Attr>,
    pub no_inline: bool,
    pub always_inline: bool,
    pub inline_hint: bool,
    pub no_unwind: bool,
    pub will_return: bool,
    pub noreturn: bool,
    pub optimize_none: bool,
    pub returns_twice: bool,
    pub hot: bool,
    pub cold: bool,
    pub noduplicate: bool,
    pub no_caller_saved_registers: bool,
    pub nocallback: bool,
    pub modular_format: Option<Attr>,
    pub nobuiltins: Option<Attr>,
    #[attr(dense = "i32")]
    pub allocsize: Option<Attr>,
    pub optsize: bool,
    pub minsize: bool,
    pub save_reg_params: bool,
    pub zero_call_used_regs: Option<Attr>,
    pub default_func_attrs: Option<Attr>,
    pub vec_type_hint: Option<VecTypeHint>,
    #[attr(dense = "i32")]
    pub work_group_size_hint: Option<Attr>,
    #[attr(dense = "i32")]
    pub reqd_work_group_size: Option<Attr>,
    #[attr(int = "i32")]
    pub intel_reqd_sub_group_size: Option<Attr>,
    pub uwtable_kind: Option<UWTableKind>,
    pub use_sample_profile: Option<Attr>,
    pub body: RegionId,
}

/// `attributes {..}` 里不写的 property（单独写出或由签名表示）
const FUNC_ELIDED: [&str; 10] = ["sym_name", "function_type", "arg_attrs", "res_attrs", "linkage", "CConv", "visibility_", "comdat", "unnamed_addr", "vscale_range"];

impl<'a> IRParse<'a> for LLVMFuncOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let k = parse_func_keywords(p)?;
        p.ws();
        let name = p.symbol_name()?;
        let (args, variadic) = Args::parse_variadic(p, true)?;
        let (results, res_attrs) = Args::parse_results(p)?;
        if results.len() > 1 {
            return p.err("failed to construct function type: expected zero or one function result");
        }
        let function_type = ctx.attr(AttrData::Type(super::LlvmFunc { inputs: args.types.clone(), result: results.first().copied(), variadic }.ty(ctx)));
        let vscale_range = if p.eat_kw("vscale_range") {
            p.expect("(")?;
            let lo: i64 = p.number()?;
            p.expect(",")?;
            let hi: i64 = p.number()?;
            p.expect(")")?;
            Some(VScaleRange { minRange: Const::int_attr(p.ctx(), lo, Ty::I32), maxRange: Const::int_attr(p.ctx(), hi, Ty::I32) })
        } else {
            None
        };
        let comdat = if p.eat_kw("comdat") {
            p.expect("(")?;
            let c = p.attr()?;
            p.expect(")")?;
            Some(c)
        } else {
            None
        };
        let dict = p.opt_attributes()?;
        p.ws();
        let body = if p.peek() == Some(b'{') { p.region_with_entry(ctx, ssa, args.named)? } else { p.empty_region(ssa) };
        let mut op = LLVMFuncOp {
            sym_name: Const::str_attr(ctx, &name),
            function_type,
            linkage: Some(k.linkage),
            c_conv: Some(k.cconv),
            comdat,
            arg_attrs: Args::per_value(ctx, args.attrs),
            res_attrs: Args::per_value(ctx, res_attrs),
            visibility_: Some(k.visibility),
            unnamed_addr: Some(k.unnamed_addr),
            vscale_range,
            body,
            ..Default::default()
        };
        if let Err(e) = op.__absorb_attrs(ctx, dict) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for LLVMFuncOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let mut out = String::from(" ");
        if let Some(w) = self.linkage.filter(|l| *l != Linkage::External) {
            out.push_str(w.word());
            out.push(' ');
        }
        for w in [self.visibility_.unwrap_or(Visibility::Default).word(), self.unnamed_addr.unwrap_or(UnnamedAddr::None).word()] {
            if !w.is_empty() {
                out.push_str(w);
                out.push(' ');
            }
        }
        if let Some(w) = self.c_conv.filter(|c| *c != CConv::ccc) {
            out.push_str(w.word());
            out.push(' ');
        }
        let name = Const::str_of(ctx, self.sym_name).map_or_else(|| Printer::attr_text(ctx, self.sym_name), String::from);
        out.push_str(&Printer::symbol_text(&name));
        let ty = match ctx.attr_data(self.function_type) {
            AttrData::Type(t) => super::LlvmFunc::of(*t, ctx),
            _ => None,
        };
        let (inputs, result, variadic) = ty.map(|f| (f.inputs, f.result, f.variadic)).unwrap_or_default();
        let entry = ssa.region(self.body).blocks().first().copied();
        let mut args = Args::print(p, ssa, entry, &inputs, &self.arg_attrs);
        if variadic {
            args.pop();
            args.push_str(if inputs.is_empty() { "...)" } else { ", ...)" });
        }
        out.push_str(&args);
        out.push_str(&Args::print_results(ctx, result.as_slice(), &self.res_attrs));
        if let Some(r) = self.vscale_range.and_then(|r| Some((ctx.attr_data(r.minRange).as_i64()?, ctx.attr_data(r.maxRange).as_i64()?))) {
            out.push_str(&alloc::format!(" vscale_range({}, {})", r.0, r.1));
        }
        if let Some(c) = &self.comdat {
            out.push_str(&alloc::format!(" comdat({})", Printer::attr_text(ctx, *c)));
        }
        out.push_str(&p.attributes(ctx, &self.__attrs_with_props(ctx, &FUNC_ELIDED), &[]));
        if entry.is_some() {
            out.push(' ');
            out.push_str(&p.region(ctx, ssa, self.body, false));
        }
        out
    }
}

/// 符号：链接属性取 `linkage` 字段（缺省 `external`）
impl crate::Symbol for LLVMFuncOp {
    #[inline]
    fn name<'s>(&'s self, ctx: &'s mlircontext::Context) -> &'s str {
        Const::str_of(ctx, self.sym_name).unwrap_or("")
    }

    #[inline]
    fn visibility(&self, ctx: &mlircontext::Context) -> crate::SymbolVisibility {
        crate::SymbolVisibility::from_word(self.sym_visibility.and_then(|a| Const::str_of(ctx, a)))
    }

    #[inline]
    fn linkage(&self, _: &mlircontext::Context) -> crate::Linkage {
        self.linkage.unwrap_or(Linkage::External)
    }

    fn name_at(ssa: &mlircontext::StaticSingleAssignment<'_>, op: mlircontext::OpId) -> Option<String> {
        Self::sym_name_of(ssa, op).map(|a| String::from(Const::str_of(ssa.ctx(), a).unwrap_or("")))
    }

    fn linkage_at(ssa: &mlircontext::StaticSingleAssignment<'_>, op: mlircontext::OpId) -> Option<crate::Linkage> {
        let o = ssa.op(op);
        o.is::<Self>().then(|| o.data().prop(ssa.ctx(), "linkage").and_then(|a| <Linkage as mlircontext::AttrTrait>::of(a, ssa.ctx())).unwrap_or(Linkage::External))
    }
}
