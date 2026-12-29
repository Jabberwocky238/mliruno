//! arith 方言的分区（上游 `Arith/Transforms/ShardingInterfaceImpl.cpp`）

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::{AffineMap, Const, Shaped};
use mlirformat::dialects::arith;
use mlircontext::StaticSingleAssignment;

use super::{IteratorType, Partition, Partitioner, Sharding};

/// 结果是有秩张量时它的秩
fn tensor_rank(ctx: &Context, ty: Ty) -> Option<usize> {
    match ty {
        _ if let Some(s) = Shaped::of(ty, ctx) && s.kind == mlircontext::ShapedKind::Tensor => s.dims().map(|d| d.len()),
        _ => None,
    }
}

/// 张量常量像别的张量一样切；标量常量总是全复制
impl<'a> Partition<'a> for arith::Constant {
    fn loop_iterators(&self, ssa: &StaticSingleAssignment<'_>, _: OpId) -> Vec<IteratorType> {
        let ctx = ssa.ctx();
        vec![IteratorType::Parallel; tensor_rank(ctx, self.result).unwrap_or(0)]
    }

    fn indexing_maps(&self, ssa: &StaticSingleAssignment<'_>, _: OpId) -> Vec<AffineMap> {
        let ctx = ssa.ctx();
        tensor_rank(ctx, self.result).map(|r| vec![AffineMap::identity(u32::try_from(r).unwrap_or(0))]).unwrap_or_default()
    }

    fn partition(&self, ctx: &Context, p: &mut Partitioner<'_, 'a>, op: OpId, _: &[ValueId], _: &[Sharding], result_shardings: &[Sharding]) -> Result<Vec<ValueId>, String> {
        let AttrData::Builtin { name, body, .. } = ctx.attr_data(self.value) else {
            let c = p.clone_mapped(op);
            return Ok(p.ssa().op(c).results().to_vec());
        };
        if ctx.sym_str(*name) != "dense" {
            let c = p.clone_mapped(op);
            return Ok(p.ssa().op(c).results().to_vec());
        }
        // 只支持 splat 的张量常量，且要有结果分片（同上游）
        let splat = Const::of(ctx, self.value).is_some_and(|k| k.is_splat());
        let Some(s) = result_shardings.first().filter(|s| s.grid().is_some() && splat) else {
            return Err(String::from("only splat tensor constants with a result sharding can be partitioned"));
        };
        let ty = p.shard_type(ctx, self.result, s);
        let value = AttrData::Builtin { name: name.clone(), body: body.clone(), ty: Some(ty.clone()) };
        let h_result = ty;
        let c = p.create(&arith::Constant { value: ctx.attr(value), result: h_result, ..Default::default() });
        Ok(p.ssa().op(c).results().to_vec())
    }
}
