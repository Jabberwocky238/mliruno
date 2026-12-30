//! `func.func` 参数上的属性（`arg_attrs`：每个参数一个字典）：缓冲化读 `bufferization.writable`、
//! `bufferization.buffer_layout`，分析时写 `bufferization.access`，结束时去掉。

use crate::consts::{CtxBuild, Signature};
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Sym, Context};
use mlirformat::dialects::func::FuncOp;

/// 函数 `f` 的参数属性
pub(crate) struct ArgAttrs<'f> {
    f: &'f mut FuncOp,
}

impl<'f> ArgAttrs<'f> {
    pub(crate) fn new(f: &'f mut FuncOp) -> Self {
        Self { f }
    }

    /// 第 `i` 个参数的属性 `name`
    pub(crate) fn get<'x>(ctx: &Context, f: &'x FuncOp, i: usize, name: &str) -> Option<Attr> {
        let Some(AttrData::Array(ds)) = f.arg_attrs.map(|x| ctx.attr_data(x)) else { return None };
        let Some(AttrData::Dict(d)) = ds.get(i).map(|x| ctx.attr_data(*x)) else { return None };
        d.iter().find(|a| a.0 == ctx.sym(name)).map(|a| a.1)
    }

    /// 各参数的字典，补齐到参数个数
    fn dicts(&mut self, ctx: &Context) -> Vec<Vec<(Sym, Attr)>> {
        let n = Signature::of(ctx, self.f.function_type).map_or(0, |t| t.inputs.len());
        let mut out: Vec<Vec<(Sym, Attr)>> = match self.f.arg_attrs.take().map(|x| ctx.attr_data(x)) {
            Some(AttrData::Array(ds)) => ds.into_iter().map(|d| if let AttrData::Dict(d) = ctx.attr_data(*d) { d.to_vec() } else { Vec::new() }).collect(),
            _ => Vec::new(),
        };
        out.resize_with(n.max(out.len()), Vec::new);
        out
    }

    /// 设第 `i` 个参数的属性 `name`（字典按名字有序）
    pub(crate) fn set(&mut self, ctx: &Context, i: usize, name: &str, value: Attr) {
        let mut ds = self.dicts(ctx);
        let d = &mut ds[i];
        d.retain(|a| a.0 != ctx.sym(name));
        let at = d.iter().position(|a| ctx.sym_str(a.0) > name).unwrap_or(d.len());
        d.insert(at, (ctx.sym(&alloc::string::String::from(name)), value));
        self.f.arg_attrs = ctx.dicts(ds);
    }

    /// 去掉各参数的属性 `name`；返回有没有去掉
    pub(crate) fn remove(&mut self, ctx: &Context, name: &str) -> bool {
        let mut ds = self.dicts(ctx);
        let before: usize = ds.iter().map(|d| d.len()).sum();
        for d in &mut ds {
            d.retain(|a| a.0 != ctx.sym(name));
        }
        let after: usize = ds.iter().map(|d| d.len()).sum();
        self.f.arg_attrs = ctx.dicts(ds);
        before != after
    }
}
