//! 一个代码生成单元（CGU）：逐个单态项翻译，拼成 `module` 的 llvm 方言文本。

use rustc_attr_ir::Linkage;
use rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags;
use rustc_middle::mono::MonoItem;
use rustc_middle::ty::TyCtxt;
use rustc_span::Symbol;

use mliruno::context::Context;
use mliruno::format::Dialects;
use mliruno::format::dialects::builtin::BuiltinDialect;
use mliruno::format::dialects::llvm::LlvmDialect;
use mliruno::moremath::ThreadMulti;

use crate::cx::Cx;
use crate::function::{FnCx, Unsupported};
use crate::globals::Unit;

/// 翻译一个 CGU；有不支持的构造时报错并返回 `None`（错误已交给 rustc 的诊断）
pub(crate) fn codegen_cgu(tcx: TyCtxt<'_>, name: Symbol) -> Option<String> {
    let cx = Cx { tcx };
    let cgu = tcx.codegen_unit(name);
    let mut funcs = String::new();
    let mut unit = Unit::new(cx, name.as_str());
    let mut ok = true;
    for (item, data) in cgu.items_in_deterministic_order(tcx) {
        match item {
            MonoItem::Fn(instance) => {
                let span = tcx.def_span(instance.def_id());
                if tcx.codegen_instance_attrs(instance.def).flags.contains(CodegenFnAttrFlags::NAKED) {
                    tcx.dcx().span_err(span, "mliruno: 还不支持 naked 函数");
                    ok = false;
                    continue;
                }
                let sym = tcx.symbol_name(instance).name.to_string();
                let internal = data.linkage == Linkage::Internal;
                match FnCx::new(cx, instance, &mut unit).translate(&sym, internal) {
                    Ok(text) => {
                        funcs.push_str(&text);
                        unit.defined.insert(sym);
                    }
                    Err(Unsupported(at, what)) => {
                        tcx.dcx().span_err(at, format!("mliruno: 还不支持{what}（在 `{instance}` 里）"));
                        ok = false;
                    }
                }
            }
            MonoItem::Static(def_id) => {
                if let Err(what) = unit.define_static(def_id, data.linkage == Linkage::Internal) {
                    tcx.dcx().span_err(tcx.def_span(def_id), format!("mliruno: 还不支持{what}"));
                    ok = false;
                }
            }
            MonoItem::GlobalAsm(id) => {
                tcx.dcx().span_err(tcx.def_span(id.owner_id), "mliruno: 还不支持 global_asm!");
                ok = false;
            }
        }
    }
    if !ok {
        return None;
    }
    let (globals, decls) = match unit.finish() {
        Ok(r) => r,
        Err(what) => {
            tcx.dcx().err(format!("mliruno: 还不支持{what}"));
            return None;
        }
    };
    let mut text = String::from("module {\n");
    text.push_str(&globals);
    text.push_str(&funcs);
    for d in &decls {
        text.push_str(d);
    }
    text.push_str("}\n");
    Some(text)
}

/// `--emit=llvm-ir`：用 mliruno 解析生成的文本（不合法就是本后端的错），再按 custom 形式打印
pub(crate) fn validate(tcx: TyCtxt<'_>, text: &str) -> String {
    let mut dialects = Dialects::new();
    dialects.add(BuiltinDialect::all());
    dialects.add(LlvmDialect::all());
    let mut ctx = Context::new();
    dialects.declare_traits(&mut ctx);
    let exec = ThreadMulti::default();
    match dialects.parse(&ctx, text, &exec) {
        Ok(ssa) => dialects.print(&ctx, &ssa, false, &exec),
        Err(e) => {
            let dump = std::env::temp_dir().join("rustc_codegen_mliruno-invalid.mlir");
            let _ = std::fs::write(&dump, text);
            tcx.dcx().fatal(format!("mliruno: 后端生成的 IR 不合法: {e}（原文已写到 {}）", dump.display()))
        }
    }
}
