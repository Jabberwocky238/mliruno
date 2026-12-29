use super::*;

use mlircontext::{Attr, AttrData, Interners};

use super::common::{dialect_attr, llvm_func_parts, llvm_func_type, parse_func_keywords};
use crate::ir::Args;
use crate::{Body, Cases};
use crate::traits::LlvmTy;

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
    #[attr(dialect = "llvm.linkage", default = "<external>")]
    pub linkage: Option<Attr>,
    pub dso_local: bool,
    #[name = "CConv"]
    #[attr(dialect = "llvm.cconv", default = "<ccc>")]
    pub c_conv: Option<Attr>,
    pub comdat: Option<Attr>,
    pub convergent: bool,
    pub personality: Option<Attr>,
    #[name = "garbageCollector"]
    pub garbage_collector: Option<Attr>,
    pub passthrough: Option<Attr>,
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
    #[attr(dialect = "llvm.function_entry_count")]
    pub function_entry_count: Option<Attr>,
    #[attr(dialect = "llvm.memory_effects")]
    pub memory_effects: Option<Attr>,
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
    #[attr(dialect = "llvm.vscale_range")]
    pub vscale_range: Option<Attr>,
    #[attr(dialect = "llvm.framePointerKind")]
    pub frame_pointer: Option<Attr>,
    pub target_cpu: Option<Attr>,
    pub tune_cpu: Option<Attr>,
    pub reciprocal_estimates: Option<Attr>,
    pub prefer_vector_width: Option<Attr>,
    #[attr(dialect = "llvm.target_features")]
    pub target_features: Option<Attr>,
    pub no_signed_zeros_fp_math: Option<Attr>,
    #[attr(dialect = "llvm.denormal_fpenv")]
    pub denormal_fpenv: Option<Attr>,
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
    #[attr(dialect = "llvm.vec_type_hint")]
    pub vec_type_hint: Option<Attr>,
    #[attr(dense = "i32")]
    pub work_group_size_hint: Option<Attr>,
    #[attr(dense = "i32")]
    pub reqd_work_group_size: Option<Attr>,
    #[attr(int = "i32")]
    pub intel_reqd_sub_group_size: Option<Attr>,
    #[attr(dialect = "llvm.uwtableKind")]
    pub uwtable_kind: Option<Attr>,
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
        let itn = ssa.cfg().interners();
        let function_type = itn.attr(AttrData::Type(llvm_func_type(itn, &args.types, results.first().copied(), variadic)));
        let vscale_range = if p.eat_kw("vscale_range") {
            p.expect("(")?;
            let lo: i64 = p.number()?;
            p.expect(",")?;
            let hi: i64 = p.number()?;
            p.expect(")")?;
            Some(dialect_attr(p.interners(), "llvm.vscale_range", &alloc::format!("minRange = {lo} : i32, maxRange = {hi} : i32")))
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
        let itn = ssa.cfg().interners();
        let mut op = LLVMFuncOp {
            sym_name: Body::str_attr(itn, &name),
            function_type,
            linkage: Some(k.linkage),
            c_conv: Some(k.cconv),
            comdat,
            arg_attrs: Args::per_value(itn, args.attrs),
            res_attrs: Args::per_value(itn, res_attrs),
            visibility_: Some(k.visibility),
            unnamed_addr: Some(k.unnamed_addr),
            vscale_range,
            body,
            ..Default::default()
        };
        if let Err(e) = op.__absorb_attrs(itn, dict) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for LLVMFuncOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let mut out = String::from(" ");
        if let Some(w) = self.linkage.and_then(|a| LlvmTy::dialect_word(itn, a, "llvm.linkage")).filter(|w| *w != "external") {
            out.push_str(w);
            out.push(' ');
        }
        for w in [self.visibility_.unwrap_or(Visibility::Default).word(), self.unnamed_addr.unwrap_or(UnnamedAddr::None).word()] {
            if !w.is_empty() {
                out.push_str(w);
                out.push(' ');
            }
        }
        if let Some(w) = self.c_conv.and_then(|a| LlvmTy::dialect_word(itn, a, "llvm.cconv")).filter(|w| *w != "ccc") {
            out.push_str(w);
            out.push(' ');
        }
        let name = Body::str(itn, self.sym_name).map_or_else(|| Printer::attr_text(itn, self.sym_name), String::from);
        out.push_str(&Printer::symbol_text(&name));
        let ty = match itn.attr_data(self.function_type) {
            AttrData::Type(t) => llvm_func_parts(itn, *t),
            _ => None,
        };
        let (inputs, result, variadic) = ty.unwrap_or_default();
        let entry = ssa.region(self.body).blocks().first().copied();
        let mut args = Args::print(p, ssa, entry, &inputs, &self.arg_attrs);
        if variadic {
            args.pop();
            args.push_str(if inputs.is_empty() { "...)" } else { ", ...)" });
        }
        out.push_str(&args);
        out.push_str(&Args::print_results(itn, result.as_slice(), &self.res_attrs));
        if let Some(r) = self.vscale_range.and_then(|a| vscale_bounds(itn, a)) {
            out.push_str(&alloc::format!(" vscale_range({}, {})", r.0, r.1));
        }
        if let Some(c) = &self.comdat {
            out.push_str(&alloc::format!(" comdat({})", Printer::attr_text(itn, *c)));
        }
        out.push_str(&p.attributes(itn, &self.__attrs_with_props(itn, &FUNC_ELIDED), &[]));
        if entry.is_some() {
            out.push(' ');
            out.push_str(&p.region(ctx, ssa, self.body, false));
        }
        out
    }
}

/// `#llvm.vscale_range<minRange = a : i32, maxRange = b : i32>` 的 `(a, b)`
fn vscale_bounds(itn: &Interners, a: Attr) -> Option<(i64, i64)> {
    let body = LlvmTy::dialect_word(itn, a, "llvm.vscale_range")?;
    let num = |key: &str| -> Option<i64> {
        let rest = &body[body.find(key)? + key.len()..];
        let rest = rest.trim_start().strip_prefix('=')?.trim_start();
        let end = rest.find(|c: char| !c.is_ascii_digit() && c != '-').unwrap_or(rest.len());
        rest[..end].parse().ok()
    };
    Some((num("minRange")?, num("maxRange")?))
}

fn linkage_word(itn: &Interners, a: Option<Attr>) -> crate::Linkage {
    a.and_then(|a| LlvmTy::dialect_word(itn, a, "llvm.linkage")).and_then(<crate::Linkage as crate::Cases>::from_word).unwrap_or(crate::Linkage::External)
}

/// 符号：链接属性取 `linkage` 字段（缺省 `external`）
impl crate::Symbol for LLVMFuncOp {
    #[inline]
    fn name<'s>(&'s self, itn: &'s mlircontext::Interners) -> &'s str {
        Body::str(itn, self.sym_name).unwrap_or("")
    }

    #[inline]
    fn visibility(&self, itn: &mlircontext::Interners) -> crate::SymbolVisibility {
        crate::SymbolVisibility::from_word(self.sym_visibility.and_then(|a| Body::str(itn, a)))
    }

    #[inline]
    fn linkage(&self, itn: &mlircontext::Interners) -> crate::Linkage {
        linkage_word(itn, self.linkage)
    }

    fn name_at(ssa: &mlircontext::StaticSingleAssignment<'_>, op: mlircontext::OpId) -> Option<String> {
        Self::sym_name_of(ssa, op).map(|a| String::from(Body::str(ssa.cfg().interners(), a).unwrap_or("")))
    }

    fn linkage_at(ssa: &mlircontext::StaticSingleAssignment<'_>, op: mlircontext::OpId) -> Option<crate::Linkage> {
        ssa.op(op).is::<Self>().then(|| linkage_word(ssa.cfg().interners(), Self::linkage_of(ssa, op)))
    }
}
