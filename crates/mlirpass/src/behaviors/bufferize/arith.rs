//! arith 方言的可缓冲化（上游 `Arith/Transforms/BufferizableOpInterfaceImpl.cpp`）。

use mlirformat::Printer;
use crate::consts::CtxBuild;
use crate::BufferizeError;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, OpId, ShapedKind, Ty, TypeData, Context};
use mlirformat::Shaped;
use mlircontext::At;
use mlirformat::dialects::{arith, memref};

use super::{Alias, BufferAnalysis, Bufferize, Bufferizer, LayoutMap, Relation};

/// 张量常量放进模块里的 `memref.global`，取它的地址（没有张量操作数）
impl<'a> Bufferize<'a> for arith::Constant {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    /// 缓冲化成只读的 `memref.get_global`，不可写
    fn writable(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: mlircontext::ValueId) -> bool {
        false
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let ty = &self.result.clone();
        if !Shaped::tensor(*ty, ctx).is_some_and(|t| t.rank().is_some()) {
            return Err(BufferizeError::from(""));
        }
        let Some(space) = b.analysis().default_memory_space(ctx, *ty) else { return Err(BufferizeError::from("could not infer memory space")) };
        let ssa = b.ssa();
        let Some(module) = ssa.op(op).ancestors().find(|&o| ssa.op(o).is::<mlirformat::dialects::builtin::ModuleOp>()) else { return Err(BufferizeError::from("")) };
        let Some(&top) = ssa.op(module).regions().first().and_then(|&r| ssa.region(r).blocks().first()) else { return Err(BufferizeError::from("")) };
        let alignment = b.options().alignment;
        let align_attr = (alignment != 0).then(|| ctx.integer(i128::from(alignment as i64), Ty::I64));
        // 已有初值、对齐相同的全局量直接用
        let found = ssa.block(top).ops().find_map(|o| {
            let g = ssa.op(o).get::<memref::GlobalOp>()?;
            (g.initial_value.as_ref() == Some(&self.value) && g.alignment == align_attr).then_some(g)
        });
        let global = match found {
            Some(g) => g,
            None => {
                let s = Shaped::of(*ty, ctx).expect("有秩张量");
                let dims: Vec<String> = s.shape.into_iter().flatten().map(|d| match d { Dim::Static(n) | Dim::Scalable(n) => format!("{n}"), Dim::Dynamic => String::from("?") }).collect();
                let base = format!("__constant_{}x{}", dims.join("x"), Printer::type_text(ctx, s.elem));
                let taken = |n: &str| ssa.block(top).ops().any(|o| ssa.op(o).get::<memref::GlobalOp>().is_some_and(|g| g.sym_name == n));
                let mut name = base.clone();
                let mut k = 0;
                while taken(&name) {
                    name = format!("{base}_{k}");
                    k += 1;
                }
                let memref_ty = BufferAnalysis::memref_of(ctx, *ty, LayoutMap::Identity, None);
                let memref_ty = match (Shaped::of(memref_ty, ctx), space) {
                    (Some(m), Some(space)) => {
                        let extras: Vec<Attr> = m.extras.iter().copied().chain([space]).collect();
                        ctx.shaped(Shaped { extras: &extras, ..m })
                    }
                    _ => memref_ty,
                };
                let g = memref::GlobalOp {
                    sym_name: name,
                    sym_visibility: Some(String::from("private")),
                    type_: memref_ty,
                    initial_value: Some(self.value.clone()),
                    constant: true,
                    alignment: align_attr,
                    ..Default::default()
                };
                b.rw().create_at(&g, At::Start(top));
                g
            }
        };
        let get = memref::GetGlobalOp { name: ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&global.sym_name)]).into())), result: global.type_, ..Default::default() };
        b.replace_with(ctx, op, &get);
        Ok(())
    }
}

/// 张量上的 `index_cast` 改成 memref 上的（元素类型换掉，形状、布局、内存空间照旧）
impl<'a> Bufferize<'a> for arith::IndexCast {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, _: usize) -> Vec<Alias> {
        alloc::vec![Alias::equivalent(a.ssa().op(op).results()[0])]
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let source = b.buffer(ctx, self.input)?;
        let Some(s) = Shaped::of(b.ssa().value(source).ty(), ctx) else { return Err(BufferizeError::from("")) };
        let out = ctx.ty(TypeData::Shaped { kind: ShapedKind::MemRef, shape: s.shape.map(Into::into), elem: ctx.elem(self.out), extras: s.extras.into() });
        let h = out;
        b.replace_with(ctx, op, &arith::IndexCast { input: source, out: h, ..Default::default() });
        Ok(())
    }
}

/// 张量上的 `select` 改成选缓冲区；两边类型不同时都转成全动态布局
impl<'a> Bufferize<'a> for arith::Select {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, _: usize) -> Vec<Alias> {
        alloc::vec![Alias { value: a.ssa().op(op).results()[0], relation: Relation::Equivalent, definite: false }]
    }

    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, _: mlircontext::ValueId, stack: &mut Vec<mlircontext::ValueId>) -> Result<Ty, BufferizeError> {
        let t = a.buffer_type_in(ctx, self.true_value, stack)?;
        let f = a.buffer_type_in(ctx, self.false_value, stack)?;
        if t == f {
            return Ok(t);
        }
        BufferAnalysis::reconcile(ctx, t, f).ok_or_else(|| BufferizeError::from("incompatible buffer types on true/false operands"))
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        if b.ssa().value(self.condition).ty() != mlircontext::Ty::I1 {
            return Err(BufferizeError::from("'arith.select' op only i1 condition values are supported"));
        }
        let mut t = b.buffer(ctx, self.true_value)?;
        let mut f = b.buffer(ctx, self.false_value)?;
        let (tt, ft) = (b.ssa().value(t).ty(), b.ssa().value(f).ty());
        if tt != ft {
            let target = BufferAnalysis::reconcile(ctx, tt, ft).ok_or_else(|| BufferizeError::from("incompatible buffer types on true/false operands"))?;
            if tt != target {
                t = b.cast(target.clone(), t, op);
            }
            if ft != target {
                f = b.cast(target, f, op);
            }
        }
        let result_id = b.ssa().value(t).ty();
        b.replace_with(ctx, op, &arith::Select { condition: self.condition, true_value: t, false_value: f, result: result_id, ..Default::default() });
        Ok(())
    }
}
