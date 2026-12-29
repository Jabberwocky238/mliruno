//! `func.func` 参数上的属性（`arg_attrs`：每个参数一个字典）：缓冲化读 `bufferization.writable`、
//! `bufferization.buffer_layout`，分析时写 `bufferization.access`，结束时去掉。

use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Sym};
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
    pub(crate) fn get<'x>(f: &'x FuncOp, i: usize, name: &str) -> Option<Attr> {
        let Some(AttrData::Array(ds)) = &f.arg_attrs else { return None };
        let Some(AttrData::Dict(d)) = ds.get(i) else { return None };
        d.iter().find(|a| a.name == name)?.value.as_ref()
    }

    /// 各参数的字典，补齐到参数个数
    fn dicts(&mut self) -> Vec<Vec<(Sym, Attr)>> {
        let n = self.f.function_type.function().map_or(0, |t| t.inputs.len());
        let mut out: Vec<Vec<(Sym, Attr)>> = match self.f.arg_attrs.take() {
            Some(AttrData::Array(ds)) => ds.into_iter().map(|d| if let AttrData::Dict(d) = d { d } else { Vec::new() }).collect(),
            _ => Vec::new(),
        };
        out.resize_with(n.max(out.len()), Vec::new);
        out
    }

    /// 设第 `i` 个参数的属性 `name`（字典按名字有序）
    pub(crate) fn set(&mut self, i: usize, name: &str, value: Attr) {
        let mut ds = self.dicts();
        let d = &mut ds[i];
        d.retain(|a| a.name != name);
        let at = d.iter().position(|a| &*a.name > name).unwrap_or(d.len());
        d.insert(at, NamedAttr { name: Str::from(alloc::string::String::from(name)), value: Some(value) });
        self.f.arg_attrs = Attribute::dicts(ds);
    }

    /// 去掉各参数的属性 `name`；返回有没有去掉
    pub(crate) fn remove(&mut self, name: &str) -> bool {
        let mut ds = self.dicts();
        let before: usize = ds.iter().map(Vec::len).sum();
        for d in &mut ds {
            d.retain(|a| a.name != name);
        }
        let after: usize = ds.iter().map(Vec::len).sum();
        self.f.arg_attrs = Attribute::dicts(ds);
        before != after
    }
}
