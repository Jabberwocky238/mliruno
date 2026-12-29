use super::*;

use super::common::{dialect_attr, dialect_word, llvm_func_parts, llvm_func_type, parse_func_keywords};
use crate::function::parse_args_variadic;
use crate::Cases;

/// `llvm.func linkage? visibility? unnamed_addr? cconv? @name(args, ...?) -> res? vscale_range(a, b)? comdat(@c)? attributes {..}? body?`。
/// 手写，照 MLIR `LLVMFuncOp::parse` / `print`：函数类型存成 `!llvm.func<ret (args)>`，没有结果时为 `void`。
#[mlir::op(
    "llvm.func",
    traits(AffineScope, AutomaticAllocationScope, IsIsolatedFromAbove, StrAttr(sym_name), StrAttr(sym_visibility), StrAttr(garbage_collector), ArrayAttr(passthrough), StrAttr(section), I64Attr(alignment), StrAttr(target_cpu), StrAttr(tune_cpu), StrAttr(reciprocal_estimates), StrAttr(prefer_vector_width), BoolAttr(no_signed_zeros_fp_math), StrAttr(fp_contract), StrAttr(instrument_function_entry), StrAttr(instrument_function_exit), StrAttr(modular_format), ArrayAttr(nobuiltins), DenseI32ArrayAttr(allocsize), StrAttr(zero_call_used_regs), DenseI32ArrayAttr(work_group_size_hint), DenseI32ArrayAttr(reqd_work_group_size), I32Attr(intel_reqd_sub_group_size), BoolAttr(use_sample_profile)),
    verify(Func(linkage, no_inline, always_inline, optimize_none))
)]
pub struct LLVMFuncOp {
    pub sym_name: Attribute<'static>,
    pub sym_visibility: Option<Attribute<'static>>,
    pub function_type: Attribute<'static>,
    #[attr(dialect = "llvm.linkage", default = "<external>")]
    pub linkage: Option<Attribute<'static>>,
    pub dso_local: bool,
    #[name = "CConv"]
    #[attr(dialect = "llvm.cconv", default = "<ccc>")]
    pub c_conv: Option<Attribute<'static>>,
    pub comdat: Option<Attribute<'static>>,
    pub convergent: bool,
    pub personality: Option<Attribute<'static>>,
    #[name = "garbageCollector"]
    pub garbage_collector: Option<Attribute<'static>>,
    pub passthrough: Option<Attribute<'static>>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.function_entry_count")]
    pub function_entry_count: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.memory_effects")]
    pub memory_effects: Option<Attribute<'static>>,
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
    pub section: Option<Attribute<'static>>,
    pub unnamed_addr: Option<UnnamedAddr>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.vscale_range")]
    pub vscale_range: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.framePointerKind")]
    pub frame_pointer: Option<Attribute<'static>>,
    pub target_cpu: Option<Attribute<'static>>,
    pub tune_cpu: Option<Attribute<'static>>,
    pub reciprocal_estimates: Option<Attribute<'static>>,
    pub prefer_vector_width: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.target_features")]
    pub target_features: Option<Attribute<'static>>,
    pub no_signed_zeros_fp_math: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.denormal_fpenv")]
    pub denormal_fpenv: Option<Attribute<'static>>,
    pub fp_contract: Option<Attribute<'static>>,
    pub instrument_function_entry: Option<Attribute<'static>>,
    pub instrument_function_exit: Option<Attribute<'static>>,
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
    pub modular_format: Option<Attribute<'static>>,
    pub nobuiltins: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub allocsize: Option<Attribute<'static>>,
    pub optsize: bool,
    pub minsize: bool,
    pub save_reg_params: bool,
    pub zero_call_used_regs: Option<Attribute<'static>>,
    pub default_func_attrs: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.vec_type_hint")]
    pub vec_type_hint: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub work_group_size_hint: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub reqd_work_group_size: Option<Attribute<'static>>,
    #[attr(int = "i32")]
    pub intel_reqd_sub_group_size: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.uwtableKind")]
    pub uwtable_kind: Option<Attribute<'static>>,
    pub use_sample_profile: Option<Attribute<'static>>,
    pub body: RegionId,
}

/// `attributes {..}` 里不写的 property（单独写出或由签名表示）
const FUNC_ELIDED: [&str; 10] = ["sym_name", "function_type", "arg_attrs", "res_attrs", "linkage", "CConv", "visibility_", "comdat", "unnamed_addr", "vscale_range"];

impl<'a> IRParse<'a> for LLVMFuncOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let k = parse_func_keywords(p)?;
        p.ws();
        let name = String::from(p.symbol_name()?);
        let (args, variadic) = parse_args_variadic(p, true)?;
        let (results, res_attrs) = parse_results(p)?;
        if results.len() > 1 {
            return p.err("failed to construct function type: expected zero or one function result");
        }
        let function_type = {
            let itn = ssa.interners();
            Attribute::Type(itn.legacy_type(llvm_func_type(itn, &args.types, results.first().copied(), variadic)).clone())
        };
        let vscale_range = if p.eat_kw("vscale_range") {
            p.expect("(")?;
            let lo: i64 = p.number()?;
            p.expect(",")?;
            let hi: i64 = p.number()?;
            p.expect(")")?;
            Some(dialect_attr("llvm.vscale_range", &alloc::format!("minRange = {lo} : i32, maxRange = {hi} : i32")))
        } else {
            None
        };
        let comdat = if p.eat_kw("comdat") {
            p.expect("(")?;
            let c = p.attr()?.into_static();
            p.expect(")")?;
            Some(c)
        } else {
            None
        };
        let dict = p.opt_attributes()?;
        p.ws();
        let body = if p.peek() == Some(b'{') { p.region_with_entry(ctx, ssa, args.named)? } else { p.empty_region(ssa) };
        let mut op = LLVMFuncOp {
            sym_name: Attribute::Str { lit: Str::Owned(name), ty: None },
            function_type,
            linkage: Some(k.linkage),
            c_conv: Some(k.cconv),
            comdat,
            arg_attrs: per_value(args.attrs),
            res_attrs: per_value(res_attrs),
            visibility_: Some(k.visibility),
            unnamed_addr: Some(k.unnamed_addr),
            vscale_range,
            body,
            ..Default::default()
        };
        if let Err(e) = op.__absorb_attrs(ssa.interners(), dict) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for LLVMFuncOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = String::from(" ");
        if let Some(w) = self.linkage.as_ref().and_then(|a| dialect_word(a, "llvm.linkage")).filter(|w| *w != "external") {
            out.push_str(w);
            out.push(' ');
        }
        for w in [self.visibility_.unwrap_or(Visibility::Default).word(), self.unnamed_addr.unwrap_or(UnnamedAddr::None).word()] {
            if !w.is_empty() {
                out.push_str(w);
                out.push(' ');
            }
        }
        if let Some(w) = self.c_conv.as_ref().and_then(|a| dialect_word(a, "llvm.cconv")).filter(|w| *w != "ccc") {
            out.push_str(w);
            out.push(' ');
        }
        let name = match &self.sym_name {
            Attribute::Str { lit, .. } => lit.to_string(),
            a => alloc::format!("{a}"),
        };
        out.push_str(&crate::Printer::symbol_text(&name));
        let ty = match &self.function_type {
            Attribute::Type(t) => llvm_func_parts(ssa.interners(), ssa.interners().legacy_ty(t)),
            _ => None,
        };
        let (inputs, result, variadic) = ty.unwrap_or_default();
        let entry = ssa.region(self.body).blocks().first().copied();
        let mut args = print_args(p, ssa, entry, &inputs, &self.arg_attrs);
        if variadic {
            args.pop();
            args.push_str(if inputs.is_empty() { "...)" } else { ", ...)" });
        }
        out.push_str(&args);
        out.push_str(&print_results(ssa.interners(), result.as_slice(), &self.res_attrs));
        if let Some(r) = self.vscale_range.as_ref().and_then(vscale_bounds) {
            out.push_str(&alloc::format!(" vscale_range({}, {})", r.0, r.1));
        }
        if let Some(c) = &self.comdat {
            out.push_str(&alloc::format!(" comdat({c})"));
        }
        out.push_str(&p.attributes(&self.__attrs_with_props(ssa.interners(), &FUNC_ELIDED), &[]));
        if entry.is_some() {
            out.push(' ');
            out.push_str(&p.region(ctx, ssa, self.body, false));
        }
        out
    }
}

/// `#llvm.vscale_range<minRange = a : i32, maxRange = b : i32>` 的 `(a, b)`
fn vscale_bounds(a: &Attribute<'_>) -> Option<(i64, i64)> {
    let body = dialect_word(a, "llvm.vscale_range")?;
    let num = |key: &str| -> Option<i64> {
        let rest = &body[body.find(key)? + key.len()..];
        let rest = rest.trim_start().strip_prefix('=')?.trim_start();
        let end = rest.find(|c: char| !c.is_ascii_digit() && c != '-').unwrap_or(rest.len());
        rest[..end].parse().ok()
    };
    Some((num("minRange")?, num("maxRange")?))
}

fn linkage_word(a: Option<&mlircontext::Attribute<'_>>) -> crate::Linkage {
    a.and_then(|a| super::common::dialect_word(a, "llvm.linkage")).and_then(<crate::Linkage as crate::Cases>::from_word).unwrap_or(crate::Linkage::External)
}

/// 符号：链接属性取 `linkage` 字段（缺省 `external`）
impl crate::Symbol for LLVMFuncOp {
    #[inline]
    fn name(&self) -> &str {
        match &self.sym_name {
            mlircontext::Attribute::Str { lit, .. } => lit,
            _ => "",
        }
    }

    #[inline]
    fn visibility(&self) -> crate::SymbolVisibility {
        crate::SymbolVisibility::from_word(match &self.sym_visibility {
            Some(mlircontext::Attribute::Str { lit, .. }) => Some(&**lit),
            _ => None,
        })
    }

    #[inline]
    fn linkage(&self) -> crate::Linkage {
        linkage_word(self.linkage.as_ref())
    }

    fn name_at(ssa: &crate::SsaCfg<'_>, op: mlircontext::OpId) -> Option<String> {
        Self::sym_name_of(ssa, op).map(|a| match a {
            mlircontext::Attribute::Str { lit, .. } => String::from(&**lit),
            _ => String::new(),
        })
    }

    fn linkage_at(ssa: &crate::SsaCfg<'_>, op: mlircontext::OpId) -> Option<crate::Linkage> {
        ssa.op(op).is::<Self>().then(|| linkage_word(Self::linkage_of(ssa, op)))
    }
}
