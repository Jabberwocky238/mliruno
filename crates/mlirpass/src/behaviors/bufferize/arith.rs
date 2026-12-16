//! arith 方言的可缓冲化（上游 `Arith/Transforms/BufferizableOpInterfaceImpl.cpp`）。

use crate::BufferizeError;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, OpId, Shaped, ShapedKind, ShapedType, Str, TensorType, Type};
use mlirformat::At;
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
        let ty = &b.ssa().interners().legacy_type(self.result).clone();
        if !TensorType::try_from(ty).is_ok_and(|t| t.has_rank()) {
            return Err(BufferizeError::from(""));
        }
        let Some(space) = b.analysis().default_memory_space(ty) else { return Err(BufferizeError::from("could not infer memory space")) };
        let ssa = b.ssa();
        let Some(module) = ssa.op(op).ancestors().find(|&o| ssa.op(o).is::<mlirformat::dialects::builtin::ModuleOp>()) else { return Err(BufferizeError::from("")) };
        let Some(&top) = ssa.op(module).regions().first().and_then(|&r| ssa.region(r).blocks().first()) else { return Err(BufferizeError::from("")) };
        let alignment = b.options().alignment;
        let align_attr = (alignment != 0).then(|| Attribute::i64(alignment as i64));
        // 已有初值、对齐相同的全局量直接用
        let found = ssa.block(top).ops().find_map(|o| {
            let g = ssa.op(o).get::<memref::GlobalOp>()?;
            (g.initial_value.as_ref() == Some(&self.value) && g.alignment == align_attr).then_some(g)
        });
        let global = match found {
            Some(g) => g,
            None => {
                let s = ty.shaped().expect("有秩张量");
                let dims: Vec<String> = s.shape.iter().flatten().map(|d| match d { Dim::Static(n) | Dim::Scalable(n) => format!("{n}"), Dim::Dynamic => String::from("?") }).collect();
                let base = format!("__constant_{}x{}", dims.join("x"), s.elem);
                let taken = |n: &str| ssa.block(top).ops().any(|o| ssa.op(o).get::<memref::GlobalOp>().is_some_and(|g| g.sym_name == n));
                let mut name = base.clone();
                let mut k = 0;
                while taken(&name) {
                    name = format!("{base}_{k}");
                    k += 1;
                }
                let mut memref_ty = BufferAnalysis::memref_of(ty, LayoutMap::Identity, None);
                if let (Type::Shaped(m), Some(space)) = (&mut memref_ty, space) {
                    m.extras.push(space);
                }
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
        let get = memref::GetGlobalOp { name: Attribute::SymbolRef(alloc::vec![Str::from(global.sym_name)]), result: b.ssa().interners().legacy_ty(&global.type_), ..Default::default() };
        b.replace_with(op, &get);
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
        alloc::vec![Alias::equivalent(a.ssa().op(op).result(0))]
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let source = b.buffer(self.input)?;
        let Some(s) = b.ssa().value(source).ty().shaped() else { return Err(BufferizeError::from("")) };
        let out = Type::Shaped(alloc::boxed::Box::new(Shaped {
            kind: ShapedKind::MemRef,
            shape: s.shape.clone(),
            elem: alloc::boxed::Box::new(b.ssa().interners().legacy_type(self.out).element_type().clone()),
            extras: s.extras.iter().map(Attribute::owned).collect(),
        }));
        let h = b.ssa().interners().legacy_ty(&out);
        b.replace_with(op, &arith::IndexCast { input: source, out: h, ..Default::default() });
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
        alloc::vec![Alias { value: a.ssa().op(op).result(0), relation: Relation::Equivalent, definite: false }]
    }

    fn buffer_type(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, _: mlircontext::ValueId, stack: &mut Vec<mlircontext::ValueId>) -> Result<Type<'static>, BufferizeError> {
        let t = a.buffer_type_in(self.true_value, stack)?;
        let f = a.buffer_type_in(self.false_value, stack)?;
        if t == f {
            return Ok(t);
        }
        BufferAnalysis::reconcile(&t, &f).ok_or_else(|| BufferizeError::from("incompatible buffer types on true/false operands"))
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        if b.ssa().value(self.condition).ty_id() != mlircontext::Ty::I1 {
            return Err(BufferizeError::from("'arith.select' op only i1 condition values are supported"));
        }
        let mut t = b.buffer(self.true_value)?;
        let mut f = b.buffer(self.false_value)?;
        let (tt, ft) = (b.ssa().value(t).ty().owned(), b.ssa().value(f).ty().owned());
        if tt != ft {
            let target = BufferAnalysis::reconcile(&tt, &ft).ok_or_else(|| BufferizeError::from("incompatible buffer types on true/false operands"))?;
            if tt != target {
                t = b.cast(target.clone(), t, op);
            }
            if ft != target {
                f = b.cast(target, f, op);
            }
        }
        let result_id = b.ssa().value(t).ty_id();
        let result = b.ssa().value(t).ty().owned();
        b.replace_with(op, &arith::Select { condition: self.condition, true_value: t, false_value: f, result: result_id, ..Default::default() });
        Ok(())
    }
}
