//! `WrapFuncInClass`：每个 `emitc.func @f` 包成 `emitc.class @fClass`（MLIR 的 `-wrap-emitc-func-in-class`，
//! `WrapFuncInClass.cpp`）。
//!
//! 参数变成字段 `fieldName<i>`（参数属性挪到字段上），函数改名为 `func-name`（缺省 `operator()`）、不带参数，
//! 开头用 `emitc.get_field` 取出各字段。函数用到的 `emitc.global` 也变成类的字段（`get_global` 改成 `get_field`），
//! 原来的全局变量删掉。

use crate::consts::{CtxBuild, Signature};
use alloc::string::String;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{Attr, AttrData, TypeData, OpId, Ty, ValueId};
use mlirformat::dialects::emitc;
use mlircontext::At;

use crate::{Pass, PassError, PassRewriter};

/// 把 emitc 函数包成类
pub struct WrapFuncInClass {
    func_name: String,
}

impl Default for WrapFuncInClass {
    fn default() -> Self {
        Self { func_name: String::from("operator()") }
    }
}

impl WrapFuncInClass {
    pub fn new() -> Self {
        Self::default()
    }

    /// 选项 `func-name`：类里函数的名字
    pub fn func_name(self, name: &str) -> Self {
        Self { func_name: String::from(name) }
    }
}

impl<E: Executor + Sync> Pass<E> for WrapFuncInClass {
    fn name(&self) -> &str {
        "wrap-emitc-func-in-class"
    }

    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        let ctx = rw.ctx();
        let Some(&r) = rw.ssa().op(op).regions().first() else { return Ok(()) };
        let Some(&body) = rw.ssa().region(r).blocks().first() else { return Ok(()) };
        let tops: Vec<OpId> = rw.ssa().block(body).ops().collect();
        let globals: Vec<(OpId, emitc::GlobalOp)> = tops.iter().filter_map(|&o| rw.ssa().op(o).get::<emitc::GlobalOp>().map(|g| (o, g))).collect();
        let funcs: Vec<OpId> = rw.ssa().op(op).preorder().filter(|&o| rw.ssa().op(o).is::<emitc::FuncOp>()).collect();
        // 各函数用到的全局变量（按第一次用到的先后）
        let mut used: Vec<(OpId, Vec<usize>)> = Vec::new();
        for &f in &funcs {
            let mut gs = Vec::new();
            for o in rw.ssa().op(f).preorder() {
                let Some(g) = rw.ssa().op(o).get::<emitc::GetGlobalOp>() else { continue };
                let AttrData::SymbolRef(path) = ctx.attr_data(g.name) else { continue };
                let Some(i) = globals.iter().position(|(_, d)| path.len() == 1 && ctx.sym_str(path[0]) == d.sym_name) else { continue };
                if !gs.contains(&i) {
                    gs.push(i);
                }
            }
            used.push((f, gs));
        }
        for (f, gs) in &used {
            self.wrap(rw, *f, gs.iter().map(|&i| &globals[i].1));
        }
        let mut erase: Vec<usize> = used.iter().flat_map(|(_, gs)| gs.iter().copied()).collect();
        erase.sort_unstable();
        erase.dedup();
        for i in erase {
            rw.erase(globals[i].0);
        }
        Ok(())
    }
}

impl WrapFuncInClass {
    fn wrap<'g>(&self, rw: &mut PassRewriter<'_, '_>, op: OpId, globals: impl Iterator<Item = &'g emitc::GlobalOp>) {
        let ctx = rw.ctx();
        let Some(f) = rw.ssa().op(op).get::<emitc::FuncOp>() else { return };
        let Some(sig) = Signature::of(ctx, f.function_type) else { return };
        let class = rw.create_at(&emitc::ClassOp { sym_name: mlirformat::SymbolName(ctx.str_attr(&alloc::format!("{}Class", f.sym_name))), ..Default::default() }, At::Before(op));
        let cr = rw.ssa().op(class).regions()[0];
        let cb = rw.add_block(cr);
        let arg_dicts: Vec<Attr> = match f.arg_attrs.map(|x| ctx.attr_data(x)) {
            Some(AttrData::Array(ds)) => ds.to_vec(),
            _ => Vec::new(),
        };
        let mut fields: Vec<(String, Ty)> = Vec::new();
        for (i, t) in sig.inputs.iter().enumerate() {
            let name = alloc::format!("fieldName{i}");
            let attrs = match arg_dicts.get(i).map(|a| ctx.attr_data(*a)) {
                Some(AttrData::Dict(d)) => d.to_vec(),
                _ => Vec::new(),
            };
            rw.create_at(&emitc::FieldOp { sym_name: name.clone(), type_: *t, attrs, ..Default::default() }, At::End(cb));
            fields.push((name, *t));
        }
        for g in globals {
            rw.create_at(&emitc::FieldOp { sym_name: g.sym_name.clone(), type_: g.type_, initial_value: g.initial_value, ..Default::default() }, At::End(cb));
        }
        let n = rw.create_at(
            &emitc::FuncOp { sym_name: self.func_name.clone(), function_type: ctx.ty(TypeData::Function { inputs: Vec::new().into(), results: sig.results.into() }), ..Default::default() },
            At::End(cb),
        );
        let nr = rw.ssa().op(n).regions()[0];
        rw.splice_region(f.body, nr, 0);
        if let Some(&entry) = rw.ssa().region(nr).blocks().first() {
            let args: Vec<ValueId> = rw.ssa().block(entry).args().to_vec();
            let first = rw.ssa().block(entry).first_op();
            let at = first.map_or(At::End(entry), At::Before);
            for (a, (name, t)) in args.iter().zip(&fields) {
                let result_ty = t;
                let v = rw.new_value(&emitc::GetFieldOp { field_name: ctx.symbol_ref(&name), result: *result_ty, ..Default::default() }, at);
                rw.replace_all_uses(*a, v);
            }
            for i in (0..args.len()).rev() {
                rw.erase_block_args(entry, &[i]);
            }
        }
        let gets: Vec<OpId> = rw.ssa().op(n).preorder().filter(|&o| rw.ssa().op(o).is::<emitc::GetGlobalOp>()).collect();
        for o in gets {
            let Some(g) = rw.ssa().op(o).get::<emitc::GetGlobalOp>() else { continue };
            let result_ty = g.result;
            let v = rw.new_value(&emitc::GetFieldOp { field_name: g.name, result: result_ty, ..Default::default() }, At::Before(o));
            let old = rw.ssa().op(o).results()[0];
            rw.replace_all_uses(old, v);
            rw.erase(o);
        }
        rw.erase(op);
    }
}
