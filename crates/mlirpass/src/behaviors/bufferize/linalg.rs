//! linalg 结构化 op 的可缓冲化（上游 `Linalg/Transforms/BufferizableOpInterfaceImpl.cpp` 的 `LinalgOpInterface`）：
//! 目的式 op，输出（init）被写、与对应结果等价；输入只在函数体用到它的块参数时算读。改写成操作数换成缓冲区、
//! 没有结果的同名 op，函数体原样挪过去。
//!
//! `linalg.generic` 直接实现 [`Bufferize`]；命名 op（matmul、fill、逐元素 ..）经 [`Structured`] 表项，
//! 用 `#[mlir::linalg_named]` 给出的 [`NamedStructured`] 部件，在 [`BufferizeTable::structured`] 登记。

use crate::BufferizeError;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Op, OpId, Operation, RegionId, Ty, TypeData, ValueId, Context};
use mlirformat::{AffineMap, Shaped};
use mlircontext::At;
use mlirformat::dialects::linalg::{self, NamedParts, NamedStructured};

use super::{Alias, AliasingOperand, BufferAnalysis, Bufferize, Bufferizer, BufferizeTable, Handler, Slice, TensorCopies};

/// 目的式 op 的部件
struct DstOp {
    inputs: Vec<ValueId>,
    outputs: Vec<ValueId>,
    /// 各操作数（输入再输出）的 indexing map；`None` 为各取恒等
    maps: Option<Vec<AffineMap>>,
    region: RegionId,
    /// 全部循环都是 parallel
    parallel: bool,
}

impl DstOp {
    fn named(p: NamedParts<'_>) -> Self {
        // 命名 op 的 iterator types：输出 map 用到的维 parallel，其余 reduction
        let parallel = p.maps.as_ref().is_none_or(|maps| {
            let outs = &maps[p.inputs.len()..];
            let dims = maps.first().map_or(0, |m| m.dims);
            (0..dims).all(|d| outs.iter().any(|m| m.uses_dim(d)))
        });
        Self { inputs: p.inputs.to_vec(), outputs: p.outputs.to_vec(), maps: p.maps, region: p.region, parallel }
    }

    fn generic(ctx: &Context, g: &linalg::Generic) -> Self {
        let parallel = match ctx.attr_data(g.iterator_types) {
            AttrData::Array(xs) => xs.iter().all(|x| matches!(ctx.attr_data(*x), AttrData::Extended { ext, .. } if ext.inner() == Some("parallel"))),
            _ => false,
        };
        Self { inputs: g.inputs.clone(), outputs: g.outputs.clone(), maps: NamedParts::maps_of(ctx, &g.indexing_maps), region: g.region, parallel }
    }

    /// `linalg.reduce`：操作数前一半是输入、后一半是 init
    fn reduce(r: &linalg::Reduce) -> Self {
        let n = r.operands.len() / 2;
        Self { inputs: r.operands[..n].to_vec(), outputs: r.operands[n..].to_vec(), maps: None, region: r.combiner, parallel: false }
    }

    /// 函数体用到第 `i` 个操作数的块参数（上游 `payloadUsesValueFromOperand`）
    fn reads(&self, a: &BufferAnalysis<'_, '_>, i: usize) -> bool {
        let Some(&b) = a.ssa().region(self.region).blocks().first() else { return true };
        a.ssa().block(b).args().get(i).is_none_or(|&v| a.ssa().value(v).has_uses())
    }

    fn writes(&self, i: usize) -> bool {
        i >= self.inputs.len()
    }

    fn aliases(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> Vec<Alias> {
        let Some(k) = i.checked_sub(self.inputs.len()) else { return Vec::new() };
        a.ssa().op(op).results().get(k).map(|&r| alloc::vec![Alias::equivalent(r)]).unwrap_or_default()
    }

    /// 全部循环 parallel，且给出的张量操作数的 map 都是恒等（上游 `bufferizesToElementwiseAccess`）
    fn elementwise(&self, ctx: &Context, a: &BufferAnalysis<'_, '_>, op: OpId, operands: &[usize]) -> bool {
        if !self.parallel {
            return false;
        }
        let Some(maps) = &self.maps else { return true };
        let all = a.ssa().op(op).operands();
        operands.iter().all(|&i| {
            let shaped = all.get(i).is_some_and(|&v| Shaped::of(a.ssa().value(v).ty(), ctx).and_then(|s| s.shape).is_some());
            !shaped || maps.get(i).is_some_and(AffineMap::is_identity)
        })
    }

    /// 操作数换成缓冲区（标量照旧），建没有结果的同名 op，函数体挪过去，结果换成输出缓冲区
    fn bufferize<'a>(&self, ctx: &Context, op: OpId, mut st: Operation, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let mut operands = Vec::with_capacity(self.inputs.len() + self.outputs.len());
        for &v in &self.inputs {
            operands.push(if BufferAnalysis::is_tensor(ctx, b.ssa().value(v).ty()) { b.buffer(ctx, v)? } else { v });
        }
        let mut outputs = Vec::with_capacity(self.outputs.len());
        for &v in &self.outputs {
            outputs.push(b.buffer(ctx, v)?);
        }
        operands.extend(&outputs);
        st.operands = operands.into_iter().collect();
        st.results.clear();
        for g in st.result_groups.iter_mut() {
            *g = 0;
        }
        st.attrs = b.ssa().op(op).attrs().to_vec();
        st.loc = b.ssa().op(op).data().loc();
        let name = String::from(b.ssa().op(op).name());
        let new = b.rw().create_state(name, st, At::Before(op));
        let dst = b.ssa().op(new).regions()[0];
        b.rw().inline_region(self.region, dst);
        b.replace(ctx, op, &outputs);
        Ok(())
    }
}

impl<'a> Bufferize<'a> for linalg::Generic {
    fn reads(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        let ctx = a.ssa().ctx();
        DstOp::generic(ctx, self).reads(a, i)
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        let ctx = _.ssa().ctx();
        DstOp::generic(ctx, self).writes(i)
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        let ctx = a.ssa().ctx();
        DstOp::generic(ctx, self).aliases(a, op, i)
    }

    fn elementwise(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, operands: &[usize]) -> bool {
        let ctx = a.ssa().ctx();
        DstOp::generic(ctx, self).elementwise(ctx, a, op, operands)
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let st = linalg::Generic { result_tensors: Vec::new(), ..self.clone() }.state(b.ssa().ctx());
        DstOp::generic(ctx, self).bufferize(ctx, op, st, b)
    }
}

/// `linalg.reduce`：操作数前一半是输入、后一半是 init；有归约维，不是逐元素
impl<'a> Bufferize<'a> for linalg::Reduce {
    fn reads(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        DstOp::reduce(self).reads(a, i)
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        DstOp::reduce(self).writes(i)
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        DstOp::reduce(self).aliases(a, op, i)
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let st = linalg::Reduce { result: Vec::new(), ..self.clone() }.state(b.ssa().ctx());
        DstOp::reduce(self).bufferize(ctx, op, st, b)
    }
}

/// 命名结构化 op `T` 的表项
pub struct Structured<T> {
    ty: core::marker::PhantomData<fn() -> T>,
    /// 是把唯一输入整个写进 init 的子集插入（`linalg.copy`，上游 `LinalgCopyOpSubsetInsertionOpInterface`）
    copy: bool,
}

impl<T: Op + NamedStructured> Structured<T> {
    fn get(a: &BufferAnalysis<'_, '_>, op: OpId) -> Option<DstOp> {
        let t = a.ssa().op(op).get::<T>()?;
        Some(DstOp::named(t.parts(a.ssa())))
    }
}

impl<T: Op + NamedStructured + 'static> Handler for Structured<T> {
    fn reads(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool {
        Self::get(a, op).is_none_or(|d| d.reads(a, i))
    }

    fn writes(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool {
        Self::get(a, op).is_none_or(|d| d.writes(i))
    }

    fn aliases(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> Vec<Alias> {
        let ctx = a.ssa().ctx();
        match Self::get(a, op) {
            Some(d) => d.aliases(a, op, i),
            None => a.unknown_aliases(ctx, op),
        }
    }

    fn buffer_type(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let ctx = a.ssa().ctx();
        a.default_buffer_type(ctx, op, v, stack)
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, '_>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let Some(t) = b.ssa().op(op).get::<T>() else { return Err(BufferizeError::from("op 结构体与登记的类型不符")) };
        let d = DstOp::named(t.parts(b.ssa()));
        let mut st = t.state(b.ssa().ctx());
        st.results.clear();
        d.bufferize(ctx, op, st, b)
    }

    fn tensor_semantics(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> bool {
        let ctx = a.ssa().ctx();
        a.default_tensor_semantics(ctx, op)
    }

    fn writable(&self, a: &BufferAnalysis<'_, '_>, _: OpId, v: ValueId) -> bool {
        matches!(a.ssa().value(v).def(), mlircontext::Def::Result(..))
    }

    fn must_in_place(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool {
        let ctx = a.ssa().ctx();
        Shaped::tensor(a.ssa().value(a.ssa().op(op).operands()[i]).ty(), ctx).is_some_and(|t| !t.rank().is_some())
    }

    fn not_conflicting(&self, _: &BufferAnalysis<'_, '_>, _: OpId, _: (OpId, usize), _: (OpId, usize)) -> bool {
        false
    }

    fn elementwise(&self, a: &BufferAnalysis<'_, '_>, op: OpId, operands: &[usize]) -> bool {
        let ctx = a.ssa().ctx();
        Self::get(a, op).is_some_and(|d| d.elementwise(ctx, a, op, operands))
    }

    fn allocation(&self, _: &BufferAnalysis<'_, '_>, _: OpId, _: ValueId) -> bool {
        false
    }

    fn repetitive(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool {
        a.region_reaches(op, i, i)
    }

    fn parallel(&self, _: &BufferAnalysis<'_, '_>, _: OpId, _: usize) -> bool {
        false
    }

    fn result_writes(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId) -> bool {
        let ctx = a.ssa().ctx();
        a.default_result_writes(ctx, op, v)
    }

    fn aliasing_operands(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId) -> Vec<AliasingOperand> {
        let ctx = a.ssa().ctx();
        a.default_aliasing_operands(ctx, op, v)
    }

    fn subset_insertion(&self, _: &BufferAnalysis<'_, '_>, _: OpId) -> Option<(usize, usize)> {
        self.copy.then_some((0, 1))
    }

    fn subset_extraction(&self, _: &BufferAnalysis<'_, '_>, _: OpId) -> Option<usize> {
        None
    }

    fn subset(&self, _: &BufferAnalysis<'_, '_>, _: OpId) -> Option<Slice> {
        None
    }

    fn whole_destination(&self, _: &BufferAnalysis<'_, '_>, _: OpId) -> bool {
        self.copy
    }

    /// `linalg.copy`：插入处就是整个 init
    fn build_subset_extraction(&self, op: OpId, b: &mut Bufferizer<'_, '_, '_>, _: OpId) -> Option<ValueId> {
        self.copy.then(|| b.ssa().op(op).operands()[1])
    }

    fn subset_extraction_values(&self, a: &BufferAnalysis<'_, '_>, op: OpId) -> Vec<ValueId> {
        if self.copy { alloc::vec![a.ssa().op(op).operands()[1]] } else { Vec::new() }
    }

    fn verify_analysis(&self, _: &BufferAnalysis<'_, '_>, _: OpId) -> Result<(), BufferizeError> {
        Ok(())
    }

    fn resolve_conflicts(&self, op: OpId, b: &mut Bufferizer<'_, '_, '_>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        TensorCopies::new(b).resolve(ctx, op)
    }
}

impl BufferizeTable {
    /// 登记命名结构化 op `T`
    pub fn structured<T: Op + NamedStructured + 'static>(&mut self) -> &mut Self {
        self.table.push(alloc::format!("{}.{}", <T as Op>::DIALECT, <T as Op>::NAME), Box::new(Structured::<T> { ty: core::marker::PhantomData, copy: false }));
        self
    }

    /// 登记 `linalg.copy` 一类：命名结构化 op，同时是整个目的的子集插入
    pub fn structured_copy<T: Op + NamedStructured + 'static>(&mut self) -> &mut Self {
        self.table.push(alloc::format!("{}.{}", <T as Op>::DIALECT, <T as Op>::NAME), Box::new(Structured::<T> { ty: core::marker::PhantomData, copy: true }));
        self
    }
}

/// `linalg.softmax`：写输出（第 1 个操作数）、只读输入
impl<'a> Bufferize<'a> for linalg::SoftmaxOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i == 0
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i == 1
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        if i != 1 {
            return Vec::new();
        }
        alloc::vec![Alias::equivalent(a.ssa().op(op).results()[0])]
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let input = b.buffer(ctx, self.input)?;
        let output = b.buffer(ctx, self.output)?;
        b.rw().create(&linalg::SoftmaxOp { input, output, result: Vec::new(), ..self.clone() }, op);
        b.replace(ctx, op, &[output]);
        Ok(())
    }
}

/// `linalg.pack`：写目的（第 1 个操作数），读其余
impl<'a> Bufferize<'a> for linalg::PackOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i != 1
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i == 1
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        if i != 1 {
            return Vec::new();
        }
        alloc::vec![Alias::equivalent(a.ssa().op(op).results()[0])]
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let source = b.buffer(ctx, self.source)?;
        let dest = b.buffer(ctx, self.dest)?;
        b.rw().create(&linalg::PackOp { source, dest, result: Vec::new(), ..self.clone() }, op);
        b.replace(ctx, op, &[dest]);
        Ok(())
    }
}

/// `linalg.unpack`：写目的（第 1 个操作数），读其余
impl<'a> Bufferize<'a> for linalg::UnPackOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i != 1
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i == 1
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        if i != 1 {
            return Vec::new();
        }
        alloc::vec![Alias::equivalent(a.ssa().op(op).results()[0])]
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let source = b.buffer(ctx, self.source)?;
        let dest = b.buffer(ctx, self.dest)?;
        b.rw().create(&linalg::UnPackOp { source, dest, result: Vec::new(), ..self.clone() }, op);
        b.replace(ctx, op, &[dest]);
        Ok(())
    }
}
