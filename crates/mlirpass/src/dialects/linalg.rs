use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::ops::Range;

use mlirformat::interfaces::destination_style_op_interface::DestinationStyleOpInterface;
use mlirformat::interfaces::infer_type_op_interface::ReifyRankedShapedTypeOpInterface;
use mlirformat::interfaces::op_asm_interface::OpAsmOpInterface;
use mlirformat::interfaces::side_effect_interfaces::{ConditionallySpeculatable, MemoryEffectOpInterface};
use mlirformat::interfaces::types::{EffectInstance, Ofr, Operand, Speculatability};
use mlirformat::interfaces::Implementations;
use mlirformat::linalg::{PackOp, SoftmaxOp, UnPackOp, WinogradFilterTransformOp, WinogradInputTransformOp, WinogradOutputTransformOp};
use mlirformat::linalg_hand::*;
use mlirformat::{AffineExpr, AffineMap, Attribute, Dim, EffectKind, Error, ShapedKind, Type};

use crate::asm_names::fixed_result_name;
use crate::{BlockId, Body, BodyCx, Dialect, OpId, RegionId, Rewriter, ValueId};

#[path = "linalg_named.gen.rs"]
mod named;
pub use named::OPDSL;

pub struct OpDsl<'s> {
    pub name: &'s str,
    pub reductions: &'s [bool],
    pub maps: &'s [&'s str],
    pub attrs: &'s [IndexAttr<'s>],
}

pub struct IndexAttr<'s> {
    pub name: &'s str,
    pub syms: &'s [u32],
    pub defaults: &'s [i64],
}

/// A structured op of linalg's OpDSL: its description, if it has one
pub trait NamedStructured<'a, C: mlirformat::interfaces::Context>: mlirformat::interfaces::OpInterface<'a> {
    fn op_dsl(&self) -> Option<&OpDsl<'_>>;
}

impl<C: mlirformat::interfaces::Context> mlirformat::interfaces::Interface for dyn NamedStructured<'static, C> {
    type Dyn<'a> = dyn NamedStructured<'a, C> + 'a;
}

impl<'a> Body<'a> {
    /// The OpDSL description of the structured op `op`
    pub fn op_dsl(&self, op: OpId) -> Option<&OpDsl<'_>> {
        self.iface::<dyn NamedStructured<'static, BodyCx>>(op)?.op_dsl()
    }
}

impl OpDsl<'_> {
    pub fn rank_polymorphic(&self) -> bool {
        self.reductions.is_empty()
    }

    pub fn indexing_maps(&self, attr: impl Fn(&str) -> Option<Vec<i64>>) -> Option<Vec<AffineMap>> {
        let maps: Vec<AffineMap> = self.maps.iter().map(|m| AffineMap::parse(m.strip_prefix("affine_map")?)).collect::<Option<_>>()?;
        let first = maps.first()?;
        let mut syms: Vec<AffineExpr> = (0..first.syms).map(AffineExpr::Sym).collect();
        for a in self.attrs {
            let values = attr(a.name).unwrap_or_else(|| a.defaults.to_vec());
            for (s, v) in a.syms.iter().zip(values) {
                *syms.get_mut(*s as usize)? = AffineExpr::Const(v);
            }
        }
        Some(maps.iter().map(|m| m.replace(&[], &syms, m.dims, 0).simplified()).collect())
    }
}

pub struct LinalgDialect;


/// The operands a destination-style linalg op writes: the range of its operand indices
trait Inits {
    fn inits(&self) -> Range<usize>;
}

/// Implements `DestinationStyleOpInterface`, `MemoryEffectOpInterface`,
/// `ConditionallySpeculatable` and `ReifyRankedShapedTypeOpInterface` for linalg structured op
/// structs; `@register` registers them
macro_rules! structured {
    (@register $i:ident: STRUCTURED) => {
        structured!(@register $i: Abs, Add, BatchMatmul, BatchMatvec, BatchMmt4d, BatchReduceMatmul, BatchVecmat, Ceil, Contract, Conv1dNcwFcw, Conv1dNwcWcf, Conv1d, Conv2dNchwFchw, Conv2dNchwFchwQ, Conv2dNgchwFgchw, Conv2dNgchwGfchw, Conv2dNgchwGfchwQ, Conv2dNhwcFhwc, Conv2dNhwcFhwcQ, Conv2dNhwcHwcf, Conv2dNhwcHwcfQ, Conv2dNhwgcGfhwc, Conv2dNhwgcGfhwcQ, Conv2d, Conv3dNcdhwFcdhw, Conv3dNdhwcDhwcf, Conv3dNdhwcDhwcfQ, Conv3d, Copy, DepthwiseConv1dNcwCw, DepthwiseConv1dNwcWc, DepthwiseConv1dNwcWcm, DepthwiseConv2dNchwChw, DepthwiseConv2dNhwcHwc, DepthwiseConv2dNhwcHwcQ, DepthwiseConv2dNhwcHwcm, DepthwiseConv2dNhwcHwcmQ, DepthwiseConv3dNcdhwCdhw, DepthwiseConv3dNdhwcDhwc, DepthwiseConv3dNdhwcDhwcm, Div, DivUnsigned, Dot, Elementwise, Erf, Exp, Fill, FillRng2d, Floor, Generic, Log, Matmul, Matvec, Max, Min, Mmt4d, Mul, Negf, PoolingNchwMax, PoolingNchwSum, PoolingNcwMax, PoolingNcwSum, PoolingNdhwcMax, PoolingNdhwcMin, PoolingNdhwcSum, PoolingNhwcMax, PoolingNhwcMaxUnsigned, PoolingNhwcMin, PoolingNhwcMinUnsigned, PoolingNhwcSum, PoolingNwcMax, PoolingNwcMaxUnsigned, PoolingNwcMin, PoolingNwcMinUnsigned, PoolingNwcSum, Powf, QuantizedBatchMatmul, QuantizedMatmul, Reciprocal, Round, Rsqrt, Select, Sqrt, Square, Sub, Tanh, Vecmat);
        structured!(@named $i: Abs, Add, BatchMatmul, BatchMatvec, BatchMmt4d, BatchReduceMatmul, BatchVecmat, Ceil, Contract, Conv1dNcwFcw, Conv1dNwcWcf, Conv1d, Conv2dNchwFchw, Conv2dNchwFchwQ, Conv2dNgchwFgchw, Conv2dNgchwGfchw, Conv2dNgchwGfchwQ, Conv2dNhwcFhwc, Conv2dNhwcFhwcQ, Conv2dNhwcHwcf, Conv2dNhwcHwcfQ, Conv2dNhwgcGfhwc, Conv2dNhwgcGfhwcQ, Conv2d, Conv3dNcdhwFcdhw, Conv3dNdhwcDhwcf, Conv3dNdhwcDhwcfQ, Conv3d, Copy, DepthwiseConv1dNcwCw, DepthwiseConv1dNwcWc, DepthwiseConv1dNwcWcm, DepthwiseConv2dNchwChw, DepthwiseConv2dNhwcHwc, DepthwiseConv2dNhwcHwcQ, DepthwiseConv2dNhwcHwcm, DepthwiseConv2dNhwcHwcmQ, DepthwiseConv3dNcdhwCdhw, DepthwiseConv3dNdhwcDhwc, DepthwiseConv3dNdhwcDhwcm, Div, DivUnsigned, Dot, Elementwise, Erf, Exp, Fill, FillRng2d, Floor, Generic, Log, Matmul, Matvec, Max, Min, Mmt4d, Mul, Negf, PoolingNchwMax, PoolingNchwSum, PoolingNcwMax, PoolingNcwSum, PoolingNdhwcMax, PoolingNdhwcMin, PoolingNdhwcSum, PoolingNhwcMax, PoolingNhwcMaxUnsigned, PoolingNhwcMin, PoolingNhwcMinUnsigned, PoolingNhwcSum, PoolingNwcMax, PoolingNwcMaxUnsigned, PoolingNwcMin, PoolingNwcMinUnsigned, PoolingNwcSum, Powf, QuantizedBatchMatmul, QuantizedMatmul, Reciprocal, Round, Rsqrt, Select, Sqrt, Square, Sub, Tanh, Vecmat);
    };
    (@named $i:ident: $($op:ident),+ $(,)?) => {$(
        mlirformat::implement!($i, BodyCx, $op: NamedStructured);
    )+};
    (@register $i:ident: $($op:ident),+ $(,)?) => {$(
        mlirformat::implement!($i, BodyCx, $op: DestinationStyleOpInterface, MemoryEffectOpInterface, ConditionallySpeculatable, ReifyRankedShapedTypeOpInterface);
    )+};
    (@inputs_outputs $($op:ident),+ $(,)?) => {$(
        impl<'a> NamedStructured<'a, BodyCx> for $op<'a> {
            fn op_dsl(&self) -> Option<&OpDsl<'_>> {
                OPDSL.iter().find(|o| o.name == <$op<'a> as mlirformat::Op<'a>>::spec().name)
            }
        }

        impl Inits for $op<'_> {
            fn inits(&self) -> Range<usize> {
                self.inputs.len()..self.inputs.len() + self.outputs.len()
            }
        }

        structured!($op);
    )+};
    (@second $($op:ident),+ $(,)?) => {$(
        impl Inits for $op<'_> {
            fn inits(&self) -> Range<usize> {
                1..2
            }
        }
    )+};
    ($($op:ident),+ $(,)?) => {$(
        dps!($op);

        impl<'a> ConditionallySpeculatable<'a, BodyCx> for $op<'a> {
            fn get_speculatability(&self, b: &Body<'a>, op: OpId) -> Speculatability {
                if b[op].operands().iter().any(|v| is_memref(&b[*v].ty)) { Speculatability::NotSpeculatable } else { Speculatability::RecursivelySpeculatable }
            }
        }

        impl<'a> ReifyRankedShapedTypeOpInterface<'a, BodyCx> for $op<'a> {
            fn reify_result_shapes(&self, rw: &mut Rewriter<'_, 'a>, op: OpId) -> Result<Vec<Vec<Ofr>>, Error> {
                reify_structured(rw, op, self.inits()).ok_or_else(|| Error::from(concat!(stringify!($op), ": cannot reify the result shapes")))
            }

            reify_parts!($op);
        }
    )+};
}

/// `DestinationStyleOpInterface` and `MemoryEffectOpInterface` for a struct with `Inits`
macro_rules! dps {
    ($op:ident) => {
        impl<'a> DestinationStyleOpInterface<'a, BodyCx> for $op<'a> {
            fn get_dps_inits_mutable(&self, _: &Body<'a>, op: OpId) -> Vec<Operand> {
                self.inits().map(|i| (op, i)).collect()
            }
        }

        impl<'a> MemoryEffectOpInterface<'a, BodyCx> for $op<'a> {
            fn get_effects(&self, b: &Body<'a>, op: OpId) -> Vec<EffectInstance> {
                dps_effects(b, op, self.inits())
            }
        }
    };
}

/// `reify_shape_of_result` and `reify_dim_of_result` from `reify_result_shapes`
macro_rules! reify_parts {
    ($op:ident) => {
        fn reify_shape_of_result(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, result_index: i32) -> Result<Vec<Ofr>, Error> {
            let mut all = self.reify_result_shapes(rw, op)?;
            usize::try_from(result_index).ok().filter(|i| *i < all.len()).map(|i| all.swap_remove(i)).ok_or_else(|| Error::from(concat!(stringify!($op), ": no such result")))
        }

        fn reify_dim_of_result(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, result_index: i32, dim: i32) -> Result<Ofr, Error> {
            let shape = self.reify_shape_of_result(rw, op, result_index)?;
            usize::try_from(dim).ok().and_then(|d| shape.get(d).copied()).ok_or_else(|| Error::from(concat!(stringify!($op), ": no such dim")))
        }
    };
}

impl Dialect for LinalgDialect {
    fn namespace(&self) -> &str {
        "linalg"
    }

    fn materialize<'a>(&self, value: &mlirformat::Attribute<'a>, ty: &mlirformat::Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        crate::ArithCanon::materialize(value, ty).or_else(|| Body::complex_constant(value, ty))
    }

    fn implement(&self, i: &mut Implementations) {
        structured!(@register i: STRUCTURED);
        crate::subsets::implement_linalg_subsets(i);
        structured!(@register i: Map, Reduce, Broadcast, Transpose, WinogradFilterTransformOp, WinogradInputTransformOp, WinogradOutputTransformOp);
        mlirformat::implement!(i, BodyCx, SoftmaxOp: DestinationStyleOpInterface, MemoryEffectOpInterface, ConditionallySpeculatable, ReifyRankedShapedTypeOpInterface);
        mlirformat::implement!(i, BodyCx, PackOp: OpAsmOpInterface, DestinationStyleOpInterface, MemoryEffectOpInterface, ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, UnPackOp: OpAsmOpInterface, DestinationStyleOpInterface, MemoryEffectOpInterface, ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, Map: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, Reduce: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, Transpose: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, Broadcast: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, Generic: OpAsmOpInterface);
    }

    #[cfg(feature = "dialect.bufferization")]
    fn bufferizable(&self, name: &str) -> Option<&dyn crate::Bufferizable> {
        Self::bufferizable_op(name)
    }
}

structured!(@inputs_outputs Abs, Add, BatchMatmul, BatchMatvec, BatchMmt4d, BatchReduceMatmul, BatchVecmat, Ceil, Contract, Conv1dNcwFcw, Conv1dNwcWcf, Conv1d, Conv2dNchwFchw, Conv2dNchwFchwQ, Conv2dNgchwFgchw, Conv2dNgchwGfchw, Conv2dNgchwGfchwQ, Conv2dNhwcFhwc, Conv2dNhwcFhwcQ, Conv2dNhwcHwcf, Conv2dNhwcHwcfQ, Conv2dNhwgcGfhwc, Conv2dNhwgcGfhwcQ, Conv2d, Conv3dNcdhwFcdhw, Conv3dNdhwcDhwcf, Conv3dNdhwcDhwcfQ, Conv3d, Copy, DepthwiseConv1dNcwCw, DepthwiseConv1dNwcWc, DepthwiseConv1dNwcWcm, DepthwiseConv2dNchwChw, DepthwiseConv2dNhwcHwc, DepthwiseConv2dNhwcHwcQ, DepthwiseConv2dNhwcHwcm, DepthwiseConv2dNhwcHwcmQ, DepthwiseConv3dNcdhwCdhw, DepthwiseConv3dNdhwcDhwc, DepthwiseConv3dNdhwcDhwcm, Div, DivUnsigned, Dot, Elementwise, Erf, Exp, Fill, FillRng2d, Floor, Generic, Log, Matmul, Matvec, Max, Min, Mmt4d, Mul, Negf, PoolingNchwMax, PoolingNchwSum, PoolingNcwMax, PoolingNcwSum, PoolingNdhwcMax, PoolingNdhwcMin, PoolingNdhwcSum, PoolingNhwcMax, PoolingNhwcMaxUnsigned, PoolingNhwcMin, PoolingNhwcMinUnsigned, PoolingNhwcSum, PoolingNwcMax, PoolingNwcMaxUnsigned, PoolingNwcMin, PoolingNwcMinUnsigned, PoolingNwcSum, Powf, QuantizedBatchMatmul, QuantizedMatmul, Reciprocal, Round, Rsqrt, Select, Sqrt, Square, Sub, Tanh, Vecmat);

impl Inits for Map<'_> {
    fn inits(&self) -> Range<usize> {
        self.inputs.len()..self.inputs.len() + 1
    }
}

impl Inits for Reduce<'_> {
    fn inits(&self) -> Range<usize> {
        let n = self.operands.len();
        n / 2..n
    }
}

structured!(@second Broadcast, Transpose, WinogradFilterTransformOp, WinogradInputTransformOp, WinogradOutputTransformOp, SoftmaxOp, PackOp, UnPackOp);
structured!(Map, Reduce, Broadcast, Transpose, WinogradFilterTransformOp, WinogradInputTransformOp, WinogradOutputTransformOp);
dps!(SoftmaxOp);
dps!(PackOp);
dps!(UnPackOp);

fixed_result_name! {
    Transpose => "transposed", Broadcast => "broadcasted", PackOp => "pack", UnPackOp => "unpack",
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for Generic<'a> {
    fn get_asm_result_names(&self, _: &Body<'a>, _: OpId, _: &mut dyn FnMut(ValueId, &str)) {}

    fn get_asm_block_argument_names(&self, b: &Body<'a>, _: OpId, region: RegionId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        block_arg_names(b, region, self.inputs.len(), self.outputs.len(), "out", set_name_fn);
    }

    fn get_asm_block_names(&self, _: &Body<'a>, _: OpId, _: &mut dyn FnMut(BlockId, &str)) {}

    fn get_default_dialect(&self, _: &Body<'a>, _: OpId) -> String {
        String::new()
    }
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for Map<'a> {
    fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        if let Some(r) = b[op].results.first() {
            set_name_fn(*r, "mapped");
        }
    }

    fn get_asm_block_argument_names(&self, b: &Body<'a>, _: OpId, region: RegionId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        block_arg_names(b, region, self.inputs.len(), 1, "init", set_name_fn);
    }

    fn get_asm_block_names(&self, _: &Body<'a>, _: OpId, _: &mut dyn FnMut(BlockId, &str)) {}

    fn get_default_dialect(&self, _: &Body<'a>, _: OpId) -> String {
        String::new()
    }
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for Reduce<'a> {
    fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        if let Some(r) = b[op].results.first() {
            set_name_fn(*r, "reduced");
        }
    }

    fn get_asm_block_argument_names(&self, b: &Body<'a>, _: OpId, region: RegionId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        let n = self.operands.len();
        block_arg_names(b, region, n / 2, n / 2, "init", set_name_fn);
    }

    fn get_asm_block_names(&self, _: &Body<'a>, _: OpId, _: &mut dyn FnMut(BlockId, &str)) {}

    fn get_default_dialect(&self, _: &Body<'a>, _: OpId) -> String {
        String::new()
    }
}

/// Names the entry args of `region`: the first `inputs` `in`, the last `inits` `out`
fn block_arg_names(b: &Body<'_>, region: RegionId, inputs: usize, inits: usize, out: &str, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
    let Some(entry) = b[region].blocks.first() else { return };
    let args = &b[*entry].args;
    for a in args.iter().take(inputs) {
        set_name_fn(*a, "in");
    }
    for a in args.iter().skip(args.len().saturating_sub(inits)) {
        set_name_fn(*a, out);
    }
}

/// Whether `t` is a memref
fn is_memref(t: &Type<'_>) -> bool {
    t.shaped().is_some_and(|s| s.kind == ShapedKind::MemRef)
}

/// A destination-style op reads its memref inputs, writes its memref inits and reads those whose
/// entry block arg it uses
fn dps_effects(b: &Body<'_>, op: OpId, inits: Range<usize>) -> Vec<EffectInstance> {
    use EffectKind::{Read, Write};
    let operands = b[op].operands();
    let (ins, outs) = (&operands[..inits.start], &operands[inits]);
    let entry = b[op].regions().first().and_then(|r| b[*r].blocks.first()).map(|blk| &b[*blk].args);
    let mut out: Vec<_> = ins.iter().filter(|v| is_memref(&b[**v].ty)).map(|v| EffectInstance::on(Read, Some(*v))).collect();
    for (j, v) in outs.iter().enumerate().filter(|(_, v)| is_memref(&b[**v].ty)) {
        let used = entry.and_then(|args| args.get(ins.len() + j)).is_some_and(|a| !b[*a].uses.is_empty());
        if used {
            out.push(EffectInstance::on(Read, Some(*v)));
        }
        out.push(EffectInstance::on(Write, Some(*v)));
    }
    out
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for SoftmaxOp<'a> {
    fn get_speculatability(&self, _: &Body<'a>, _: OpId) -> Speculatability {
        if is_memref(&self.input_ty) || is_memref(&self.output_ty) { Speculatability::NotSpeculatable } else { Speculatability::RecursivelySpeculatable }
    }
}

impl<'a> ReifyRankedShapedTypeOpInterface<'a, BodyCx> for SoftmaxOp<'a> {
    fn reify_result_shapes(&self, rw: &mut Rewriter<'_, 'a>, _: OpId) -> Result<Vec<Vec<Ofr>>, Error> {
        let unranked = || Error::from("linalg.softmax: the input and output are not ranked");
        let (ins, outs) = (self.input_ty.dims().ok_or_else(unranked)?, self.output_ty.dims().ok_or_else(unranked)?);
        let sizes = (0..outs.len()).map(|d| if outs[d] != Dim::DYNAMIC { Ofr::C(ins[d]) } else { Ofr::V(rw.fold_dim(self.input, d)) }).collect();
        Ok(vec![sizes])
    }

    reify_parts!(SoftmaxOp);
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for PackOp<'a> {
    fn get_speculatability(&self, b: &Body<'a>, _: OpId) -> Speculatability {
        if !self.padding_value.is_empty() {
            return Speculatability::Speculatable;
        }
        tiled_speculatability(b, &self.static_inner_tiles, &self.inner_tiles, &b[self.dest].ty)
    }
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for UnPackOp<'a> {
    fn get_speculatability(&self, b: &Body<'a>, _: OpId) -> Speculatability {
        tiled_speculatability(b, &self.static_inner_tiles, &self.inner_tiles, &self.source_ty)
    }
}

/// A pack or unpack is speculatable when each inner tile size is a constant and the packed
/// type's matching dim is static
fn tiled_speculatability(b: &Body<'_>, static_tiles: &Attribute<'_>, dynamic: &[ValueId], packed: &Type<'_>) -> Speculatability {
    let tiles: Vec<i64> = static_tiles.dense_values().unwrap_or_default();
    let Some(shape) = packed.shape() else { return Speculatability::NotSpeculatable };
    let dims = &shape[shape.len() - tiles.len()..];
    let mut dynamic = dynamic.iter();
    for (d, t) in dims.iter().zip(&tiles) {
        let constant = *t != i64::MIN || dynamic.next().is_some_and(|v| b.int_constant(*v).is_some());
        if !constant || !matches!(d, Dim::Static(_)) {
            return Speculatability::NotSpeculatable;
        }
    }
    Speculatability::Speculatable
}

/// The shapes of a structured op's results: each init's static sizes, its dynamic ones from the
/// loop bounds the indexing maps give
fn reify_structured(rw: &mut Rewriter<'_, '_>, op: OpId, inits: Range<usize>) -> Option<Vec<Vec<Ofr>>> {
    let maps = rw.body.indexing_maps(op)?;
    let operands = rw.body[op].operands().to_vec();
    let ranks: Vec<usize> = operands.iter().map(|v| rw.body[*v].ty.dims().map_or(0, |d| d.len())).collect();
    let loops = maps.first()?.dims;
    let all: Vec<AffineExpr> = maps.iter().flat_map(|m| m.results.iter().cloned()).collect();
    let flat = all.len() as u32;
    let mut inv: Vec<Option<AffineExpr>> = vec![None; loops as usize];
    for (i, e) in all.iter().enumerate() {
        if let AffineExpr::Dim(d) = e
            && inv[*d as usize].is_none()
        {
            inv[*d as usize] = Some(AffineExpr::Dim(i as u32));
        }
    }
    let shapes_to_loops = AffineMap { dims: flat, syms: 0, results: inv.into_iter().collect::<Option<Vec<_>>>()? };
    let first: usize = ranks[..inits.start].iter().sum();
    let last = first + ranks[inits.clone()].iter().sum::<usize>();
    let results = AffineMap { dims: loops, syms: 0, results: all[first..last].to_vec() }.compose(&shapes_to_loops);
    let on_inits = |e: &AffineExpr| {
        let mut hit = false;
        e.walk(&mut |x| hit |= matches!(x, AffineExpr::Dim(d) if (first..last).contains(&(*d as usize))));
        hit
    };
    let dims: Vec<Ofr> = operands.iter().zip(&ranks).flat_map(|(v, r)| (0..*r).map(move |i| (*v, i))).collect::<Vec<_>>().into_iter().map(|(v, i)| rw.mixed_size(v, i)).collect();
    let values: Vec<Ofr> = results.results.iter().map(|e| rw.composed_folded_apply(AffineMap { dims: flat, syms: 0, results: vec![e.clone()] }, &dims)).collect();
    let mut pos = 0;
    let mut out = Vec::new();
    for init in operands[inits].iter().copied() {
        let shape = rw.body[init].ty.dims().unwrap_or_default();
        let mut sizes = Vec::new();
        for (d, s) in shape.iter().enumerate() {
            sizes.push(if *s != Dim::DYNAMIC {
                Ofr::C(*s)
            } else {
                let size = if on_inits(&results.results[pos]) { Ofr::V(rw.fold_dim(init, d)) } else { values[pos] };
                Ofr::V(rw.value_of(size))
            });
            pos += 1;
        }
        out.push(sizes);
    }
    Some(out)
}

#[cfg(feature = "dialect.bufferization")]
mod bufferizable {
    use mlirformat::linalg;
    use alloc::vec;
    use alloc::vec::Vec;

    use mlirformat::{AffineMap, Attribute, Error};

    use super::LinalgDialect;
    use crate::{buffer_of, replace_with_buffers, AliasingValue, AnalysisState, Body, Bufferizable, BufferizationOptions, OpId, Rewriter};
use mlirformat::interfaces::types::{Operand};

    struct Structured;
    struct Softmax;
    struct Relayout;

    impl LinalgDialect {
        pub(crate) fn bufferizable_op(name: &str) -> Option<&'static dyn Bufferizable> {
            match name {
                "linalg.softmax" => Some(&Softmax),
                "linalg.pack" | "linalg.unpack" => Some(&Relayout),
                "linalg.yield" | "linalg.index" => None,
                _ => Some(&Structured),
            }
        }
    }

    fn inits(b: &Body<'_>, op: OpId) -> core::ops::Range<usize> {
        b.dps_inits(op).unwrap_or(b[op].operands().len()..b[op].operands().len())
    }

    impl Bufferizable for Structured {
        fn reads(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> bool {
            let Some(blk) = b[op].regions().first().and_then(|r| b[*r].blocks.first()) else { return true };
            b[*blk].args.get(i).is_some_and(|a| !b[*a].uses.is_empty())
        }

        fn writes(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> bool {
            inits(b, op).contains(&i)
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            let r = inits(b, op);
            if r.contains(&i) { b[op].results.get(i - r.start).map(|v| vec![AliasingValue::equivalent(*v)]).unwrap_or_default() } else { Vec::new() }
        }

        fn elementwise(&self, _: &AnalysisState<'_>, b: &Body<'_>, operands: &[Operand]) -> bool {
            let Some(&(op, _)) = operands.first() else { return false };
            let parallel = match b[op].get("iterator_types") {
                Some(Attribute::Array(xs)) => xs.iter().all(|a| *a == Attribute::dialect("linalg.iterator_type", "<parallel>")),
                _ => b[op].is::<mlirformat::linalg_hand::Fill>() || b[op].is::<mlirformat::linalg_hand::Copy>() || b[op].is::<mlirformat::linalg_hand::Map>() || b[op].is::<mlirformat::linalg_hand::Elementwise>() || b[op].is::<mlirformat::linalg_hand::Add>() || b[op].is::<mlirformat::linalg_hand::Sub>() || b[op].is::<mlirformat::linalg_hand::Mul>() || b[op].is::<mlirformat::linalg_hand::Div>() || b[op].is::<mlirformat::linalg_hand::DivUnsigned>() || b[op].is::<mlirformat::linalg_hand::Max>() || b[op].is::<mlirformat::linalg_hand::Min>() || b[op].is::<mlirformat::linalg_hand::Powf>() || b[op].is::<mlirformat::linalg_hand::Exp>() || b[op].is::<mlirformat::linalg_hand::Log>() || b[op].is::<mlirformat::linalg_hand::Abs>() || b[op].is::<mlirformat::linalg_hand::Ceil>() || b[op].is::<mlirformat::linalg_hand::Floor>() || b[op].is::<mlirformat::linalg_hand::Negf>() || b[op].is::<mlirformat::linalg_hand::Reciprocal>() || b[op].is::<mlirformat::linalg_hand::Round>() || b[op].is::<mlirformat::linalg_hand::Sqrt>() || b[op].is::<mlirformat::linalg_hand::Rsqrt>() || b[op].is::<mlirformat::linalg_hand::Square>() || b[op].is::<mlirformat::linalg_hand::Tanh>() || b[op].is::<mlirformat::linalg_hand::Erf>() || b[op].is::<mlirformat::linalg_hand::Select>(),
            };
            if !parallel {
                return false;
            }
            let Some(maps) = b.indexing_maps(op) else { return false };
            operands.iter().all(|(_, i)| !matches!(&b[b[op].operands()[*i]].ty, mlirformat::Type::Shaped(s) if s.shape.is_some()) || maps.get(*i).is_some_and(AffineMap::is_identity))
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let operands = rw.body[op].operands().to_vec();
            let tensor = |b: &Body<'_>, v: crate::ValueId| crate::is_tensor(&b[v].ty);
            if !operands.iter().any(|v| tensor(rw.body, *v)) && !rw.body[op].results.iter().any(|v| tensor(rw.body, *v)) {
                return Ok(());
            }
            let r = inits(rw.body, op);
            let mut new = Vec::new();
            for (i, v) in operands.iter().enumerate() {
                if i >= r.start {
                    break;
                }
                new.push(if tensor(rw.body, *v) { buffer_of(rw, o, *v)? } else { *v });
            }
            let mut outs = Vec::new();
            for k in 0..rw.body[op].results.len() {
                outs.push(buffer_of(rw, o, operands[r.start + k])?);
            }
            new.extend(&outs);
            rw.set_before(op);
            let region = rw.body[op].regions()[0];
            let n = rw.remake(op, &new, &[]);
            let into = rw.body[n].regions()[0];
            rw.inline_region_before(region, into, None);
            replace_with_buffers(rw, op, &outs);
            Ok(())
        }
    }

    impl Bufferizable for Softmax {
        fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, (_, i): Operand) -> bool {
            i == 0
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, (_, i): Operand) -> bool {
            i == 1
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            if i == 1 { vec![AliasingValue::equivalent(b[op].results[0])] } else { Vec::new() }
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let s = rw.body[op].typed::<linalg::SoftmaxOp>().ok_or_else(|| Error("expected a linalg.softmax".into()))?.clone();
            let ib = buffer_of(rw, o, s.input)?;
            let ob = buffer_of(rw, o, s.output)?;
            let (it, ot) = (rw.body[ib].ty.clone(), rw.body[ob].ty.clone());
            rw.emit(linalg::SoftmaxOp { input: ib, output: ob, input_ty: it, output_ty: ot, result: Vec::new(), ..s });
            replace_with_buffers(rw, op, &[ob]);
            Ok(())
        }
    }

    const RELAYOUT_DEST: usize = 1;

    impl Bufferizable for Relayout {
        fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, (_, i): Operand) -> bool {
            i != RELAYOUT_DEST
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, (_, i): Operand) -> bool {
            i == RELAYOUT_DEST
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            match b[op].results.first() {
                Some(r) if i == RELAYOUT_DEST => vec![AliasingValue::equivalent(*r)],
                _ => Vec::new(),
            }
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let mut operands = rw.body[op].operands().to_vec();
            if !crate::is_tensor(&rw.body[operands[0]].ty) || !crate::is_tensor(&rw.body[operands[RELAYOUT_DEST]].ty) {
                return Err(Error(alloc::format!("'{}' op mixed tensor/buffer semantic op not supported yet", rw.body[op].name())));
            }
            operands[0] = buffer_of(rw, o, operands[0])?;
            operands[RELAYOUT_DEST] = buffer_of(rw, o, operands[RELAYOUT_DEST])?;
            let dest = operands[RELAYOUT_DEST];
            rw.set_before(op);
            rw.remake(op, &operands, &[]);
            replace_with_buffers(rw, op, &[dest]);
            Ok(())
        }
    }
}
