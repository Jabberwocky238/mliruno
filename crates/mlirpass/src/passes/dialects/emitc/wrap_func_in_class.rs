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
use mlircontext::{At, StaticSingleAssignment};

use crate::passes::conversions::Build;
use crate::{Pass, PassCx, PassError};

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

    fn run(&self, (_, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let Some(&r) = ssa.op(op).regions().first() else { return Ok(()) };
        let Some(&body) = ssa.region(r).blocks().first() else { return Ok(()) };
        let tops: Vec<OpId> = ssa.block(body).ops().collect();
        let globals: Vec<(OpId, emitc::GlobalOp)> = tops.iter().filter_map(|&o| ssa.op(o).get::<emitc::GlobalOp>().map(|g| (o, g))).collect();
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<emitc::FuncOp>()).collect();
        // 各函数用到的全局变量（按第一次用到的先后）
        let mut used: Vec<(OpId, Vec<usize>)> = Vec::new();
        for &f in &funcs {
            let mut gs = Vec::new();
            for o in ssa.op(f).preorder() {
                let Some(g) = ssa.op(o).get::<emitc::GetGlobalOp>() else { continue };
                let AttrData::SymbolRef(path) = ctx.attr_data(g.name) else { continue };
                let Some(i) = globals.iter().position(|(_, d)| path.len() == 1 && ctx.sym_str(path[0]) == d.sym_name) else { continue };
                if !gs.contains(&i) {
                    gs.push(i);
                }
            }
            used.push((f, gs));
        }
        let mut b = Build::new(ssa, cx.dialects());
        for (f, gs) in &used {
            self.wrap(&mut b, *f, gs.iter().map(|&i| &globals[i].1));
        }
        let mut erase: Vec<usize> = used.iter().flat_map(|(_, gs)| gs.iter().copied()).collect();
        erase.sort_unstable();
        erase.dedup();
        for i in erase {
            b.ssa.op_mut(globals[i].0).erase();
        }
        Ok(())
    }
}

impl WrapFuncInClass {
    fn wrap<'g>(&self, b: &mut Build<'_, '_>, op: OpId, globals: impl Iterator<Item = &'g emitc::GlobalOp>) {
        let ctx = &b.ssa.ctx().clone();
        let Some(f) = b.ssa.op(op).get::<emitc::FuncOp>() else { return };
        let Some(sig) = Signature::of(ctx, f.function_type) else { return };
        let class = b.op(&emitc::ClassOp { sym_name: mlirformat::SymbolName(ctx.str_attr(&alloc::format!("{}Class", f.sym_name))), ..Default::default() }, At::Before(op));
        let cr = b.ssa.op(class).regions()[0];
        let cb = b.ssa.region_mut(cr).add_block();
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
            b.op(&emitc::FieldOp { sym_name: name.clone(), type_: t.clone(), attrs, ..Default::default() }, At::End(cb));
            fields.push((name, t.clone()));
        }
        for g in globals {
            b.op(&emitc::FieldOp { sym_name: g.sym_name.clone(), type_: g.type_.clone(), initial_value: g.initial_value.clone(), ..Default::default() }, At::End(cb));
        }
        let n = b.op(
            &emitc::FuncOp { sym_name: self.func_name.clone(), function_type: ctx.ty(TypeData::Function { inputs: Vec::new().into(), results: sig.results.into() }), ..Default::default() },
            At::End(cb),
        );
        let nr = b.ssa.op(n).regions()[0];
        b.ssa.region_mut(f.body).splice(nr, 0);
        if let Some(&entry) = b.ssa.region(nr).blocks().first() {
            let args: Vec<ValueId> = b.ssa.block(entry).args().to_vec();
            let first = b.ssa.block(entry).first_op();
            let at = first.map_or(At::End(entry), At::Before);
            for (a, (name, t)) in args.iter().zip(&fields) {
                let result_ty = t;
                let v = b.value(&emitc::GetFieldOp { field_name: ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&name.clone())]).into())), result: *result_ty, ..Default::default() }, at);
                b.ssa.value_mut(*a).replace_all_uses(v);
            }
            for i in (0..args.len()).rev() {
                b.ssa.block_mut(entry).erase_arg(i);
            }
        }
        let gets: Vec<OpId> = b.ssa.op(n).preorder().filter(|&o| b.ssa.op(o).is::<emitc::GetGlobalOp>()).collect();
        for o in gets {
            let Some(g) = b.ssa.op(o).get::<emitc::GetGlobalOp>() else { continue };
            let result_ty = g.result;
            let v = b.value(&emitc::GetFieldOp { field_name: g.name, result: result_ty, ..Default::default() }, At::Before(o));
            let old = b.ssa.op(o).results()[0];
            b.ssa.value_mut(old).replace_all_uses(v);
            b.ssa.op_mut(o).erase();
        }
        b.ssa.op_mut(op).erase();
    }
}
