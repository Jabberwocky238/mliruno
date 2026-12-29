//! func 方言的可缓冲化（上游 `FuncBufferizableOpInterfaceImpl.cpp`），只在缓冲化函数边界时用到。
//!
//! - `func.func`：参数、返回值改成缓冲区类型（布局按 `function-boundary-type-conversion`）；参数默认可写，
//!   `bufferization.writable = false` 的不可写；`bufferization.buffer_layout` 指定参数的布局。
//! - `func.call`：被调函数分析过时按它的参数读写、返回值别名回答，否则最保守；改写时操作数类型对不上就转换或拷贝。
//! - `func.return`：只读；随所在函数一起改写。

use crate::consts::Signature;
use crate::BufferizeError;
use alloc::boxed::Box;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, TypeData, OpId, Ty, ValueId, Context};
use mlirformat::dialects::{bufferization, func};
use mlircontext::{At, Def};

use super::{Alias, AliasingOperand, ArgAttrs, BufferAnalysis, Bufferize, Bufferizer, Relation, unstructured};

impl<'a> Bufferize<'a> for func::FuncOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    /// 签名或块参数里有张量
    fn tensor_semantics(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, op: OpId) -> bool {
        let sig = Signature::of(ctx, self.function_type).is_some_and(|t| t.inputs.iter().chain(&t.results).any(BufferAnalysis::is_tensor));
        sig || a.default_tensor_semantics(ctx, op)
    }

    /// 入口块参数没有别名操作数；非入口块的块参数与前驱分支传来的操作数可能等价
    fn aliasing_operands(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId) -> Vec<AliasingOperand> {
        if unstructured::non_entry_arg(a.ssa(), v) { unstructured::arg_aliasing_operands(a, v) } else { Vec::new() }
    }

    /// 入口块参数取函数边界的类型，`bufferization.buffer_layout` 指定布局（上游 `getBufferizedFunctionArgType`）
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, op: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        match a.entry_arg(self, v) {
            Some(i) => Ok(a.function_arg_type(ctx, self, i)),
            None if unstructured::non_entry_arg(a.ssa(), v) => unstructured::arg_buffer_type(ctx, a, v, stack),
            None => a.default_buffer_type(ctx, op, v, stack),
        }
    }

    /// 入口块参数默认可写，`bufferization.writable` 优先；其余块参数可写
    fn writable(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId) -> bool {
        let ctx = a.ssa().ctx();
        let Some(i) = a.entry_arg(self, v) else { return true };
        !matches!(ArgAttrs::get(ctx, self, i, "bufferization.writable").map(|x| ctx.attr_data(x)), Some(AttrData::Bool(false)))
    }

    /// 参数与返回值改成缓冲区类型：入口块参数改类型、用 `to_tensor` 包回；各 `func.return` 的张量经 `to_buffer` 取缓冲区
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let Some(ft) = Signature::of(ctx, self.function_type) else { return Err(BufferizeError::from("'func.func' 没有函数类型")) };
        let (inputs, results) = {
            let a = b.analysis();
            let inputs: Vec<Ty> = ft.inputs.iter().enumerate().map(|(i, t)| if BufferAnalysis::is_tensor(ctx, *t) { a.function_arg_type(ctx, self, i) } else { *t }).collect();
            let results: Vec<Ty> = ft.results.iter().map(|t| if BufferAnalysis::is_tensor(ctx, *t) { a.function_type_of(ctx, *t) } else { *t }).collect();
            (inputs, results)
        };
        let mut new = self.clone();
        new.function_type = ctx.ty(TypeData::Function { inputs: inputs.into(), results: results.clone().into() });
        let blocks = b.ssa().region(self.body).blocks().to_vec();
        for (n, &blk) in blocks.iter().enumerate() {
            if n != 0 {
                b.bufferize_block_signature(ctx, blk)?;
                continue;
            }
            let args = b.ssa().block(blk).args().to_vec();
            for v in args {
                let tensor_id = b.ssa().value(v).ty();
                let tensor = b.ssa().value(v).ty();
                if !BufferAnalysis::is_tensor(ctx, tensor) {
                    continue;
                }
                let buffer = b.buffer_type(ctx, v)?;
                let uses: Vec<(OpId, usize)> = b.ssa().value(v).uses().iter().map(|u| (u.op, u.index as usize)).collect();
                let h1 = buffer;
                b.rw().set_arg_type(v, h1);
                if uses.is_empty() {
                    continue;
                }
                let t = b.rw().create_at(&bufferization::ToTensorOp { buffer: v, result: tensor_id, ..Default::default() }, At::Start(blk));
                let t = b.ssa().op(t).results()[0];
                for (u, i) in uses {
                    b.rw().set_operand(u, i, t);
                }
            }
        }
        for &blk in &blocks {
            let Some(ret) = b.ssa().block(blk).last_op() else { continue };
            if !b.ssa().op(ret).is::<func::Return>() {
                continue;
            }
            let operands = b.ssa().op(ret).operands().to_vec();
            for (i, v) in operands.into_iter().enumerate() {
                if !BufferAnalysis::is_tensor(ctx, b.ssa().value(v).ty()) {
                    continue;
                }
                let buffer = results.get(i).cloned().unwrap_or_default();
                let buffer_ty = buffer;
                let tb = b.rw().create(&bufferization::ToBufferOp { tensor: v, buffer: buffer_ty, ..Default::default() }, ret);
                let tb = b.ssa().op(tb).results()[0];
                b.rw().set_operand(ret, i, tb);
            }
        }
        b.rw().update(op, &new);
        Ok(())
    }
}

impl<'a> Bufferize<'a> for func::Call {
    /// 被调函数分析过时看它读不读这个参数，否则算读
    fn reads(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> bool {
        let ctx = a.ssa().ctx();
        match a.analyzed_callee(ctx, op) {
            Some(f) => a.state().is_some_and(|s| s.funcs().reads(f, i)),
            None => true,
        }
    }

    /// 被调函数分析过时看它写不写这个参数，否则算写
    fn writes(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> bool {
        let ctx = a.ssa().ctx();
        match a.analyzed_callee(ctx, op) {
            Some(f) => a.state().is_some_and(|s| s.funcs().writes(f, i)),
            None => true,
        }
    }

    /// 被调函数分析过时取与参数别名的返回值（只有一个且等价时一定等价），否则与全部张量结果可能别名
    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        let ctx = a.ssa().ctx();
        let (Some(f), Some(s)) = (a.analyzed_callee(ctx, op), a.state()) else { return a.unknown_aliases(ctx, op) };
        let returns = s.funcs().aliasing_returns(f, i);
        let equivalent = (returns.len() == 1).then(|| s.funcs().equivalent_arg(f, returns[0])).flatten().is_some();
        let relation = if equivalent { Relation::Equivalent } else { Relation::Unknown };
        returns.iter().map(|&r| Alias { value: a.ssa().op(op).results()[r], relation, definite: equivalent }).collect()
    }

    /// 被调函数已缓冲化时直接取它签名里的类型，否则按函数边界换算
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, op: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let Def::Result(_, j) = a.ssa().value(v).def() else { return a.default_buffer_type(ctx, op, v, stack) };
        let f = a.callee(ctx, op).ok_or_else(|| BufferizeError::from("expected CallOp to a FuncOp"))?;
        let callee = a.ssa().op(f).get::<func::FuncOp>().ok_or_else(|| BufferizeError::from("expected CallOp to a FuncOp"))?;
        let ty = &Signature::of(ctx, callee.function_type).ok_or_else(|| BufferizeError::from("'func.func' 没有函数类型"))?.results[j as usize];
        Ok(if BufferAnalysis::is_tensor(ctx, *ty) { a.function_type_of(ctx, *ty) } else { *ty })
    }

    /// 操作数换成缓冲区（类型与被调函数不符时转换或拷贝），结果换成缓冲区类型
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let results = b.ssa().op(op).results().to_vec();
        let mut types = Vec::with_capacity(results.len());
        for r in results {
            let ty = b.ssa().value(r).ty();
            types.push(if BufferAnalysis::is_tensor(ctx, ty) { b.buffer_type(ctx, r)? } else { ty });
        }
        let f = b.analysis().callee(ctx, op).ok_or_else(|| BufferizeError::from("expected CallOp to a FuncOp"))?;
        let callee = b.ssa().op(f).get::<func::FuncOp>().ok_or_else(|| BufferizeError::from("expected CallOp to a FuncOp"))?;
        let inputs = Signature::of(ctx, callee.function_type).map(|t| t.inputs.clone()).unwrap_or_default();
        let mut operands = Vec::with_capacity(self.operands.len());
        for (i, &v) in self.operands.iter().enumerate() {
            if !BufferAnalysis::is_tensor(ctx, b.ssa().value(v).ty()) {
                operands.push(v);
                continue;
            }
            let mut buffer = b.buffer(ctx, v)?;
            let mut want = inputs.get(i).cloned().unwrap_or_default();
            if BufferAnalysis::is_tensor(ctx, want) {
                // 被调函数还没缓冲化（调用成环）：按它的参数换算
                let a = b.analysis();
                want = match a.ssa().region(callee.body).blocks().first() {
                    Some(&e) => a.buffer_type(ctx, a.ssa().block(e).args()[i])?,
                    None => a.function_type_of(ctx, want),
                };
            }
            if b.ssa().value(buffer).ty() != want {
                buffer = b.cast_or_realloc(buffer, want, op).ok_or_else(|| BufferizeError::from("'func.call' 操作数的缓冲区类型无法转换"))?;
            }
            operands.push(buffer);
        }
        let results = types.iter().map(|t| t).copied().collect();
        b.replace_with(ctx, op, &func::Call { operands, results, ..self.clone() });
        Ok(())
    }
}

impl<'a> Bufferize<'a> for func::Return {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    /// 随所在的 `func.func` 一起改写
    fn bufferize(&self, _: OpId, _: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        Ok(())
    }
}
