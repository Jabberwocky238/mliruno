//! `tensor.expand_shape`: its fold and canonicalization patterns (upstream `TensorOps.cpp`)

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Const, Contains, Dim, OpId, Type, SSA};
use mlirformat::{tensor, Ofr};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: TensorRegistry<'a>> Fold<'a, O> for tensor::ExpandShapeOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(TensorFold::ExpandShape)
    }
}

impl<'a, O: TensorRegistry<'a>> Canonicalize<'a, O> for tensor::ExpandShapeOp<'a> {
    type Patterns = (ComposeExpandOfExpand<TensorShapes>, (ComposeExpandOfCollapse<TensorShapes>, (ConvertToStaticExpandShape, (ExpandWithConstant, (ExpandWithSplat, (ExpandWithFromElements, ()))))));
}

/// `ConvertToStaticExpandShape` (upstream's canonicalization pattern of the name)
pub struct ConvertToStaticExpandShape;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ConvertToStaticExpandShape {
    const NAME: &'static str = "ConvertToStaticExpandShape";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ExpandShapeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(cast) = foldable_cast(b, b.operand(op, 0)) else { return false };
        let cast_src = b.value_type(b.operand(cast, 0)).dims().unwrap_or_default();
        let r = reassociation(b, op);
        let rt = result_ty(b, op);
        let mut out = rt.dims().unwrap_or_default();
        let mut dynamic = Vec::new();
        let mut it = b.operands(op)[1..].iter();
        for (in_dim, g) in r.iter().enumerate() {
            for od in g {
                if out[*od as usize] != Dim::DYNAMIC {
                    continue;
                }
                let v = *it.next().expect("dynamic output size");
                if cast_src[in_dim] == Dim::DYNAMIC {
                    dynamic.push(v);
                    continue;
                }
                match constant_of(b, v).and_then(|a| Const::try_from(&a).ok()).filter(|c| !c.elements).and_then(|c| c.as_int()) {
                    Some(c) => out[*od as usize] = c.signed() as i64,
                    None => dynamic.push(v),
                }
            }
        }
        if b.operands(op).len() - 1 == dynamic.len() {
            return false;
        }
        let src = b.operand(op, 0);
        let src_ty = b.value_type(src).clone();
        let elem = src_ty.element_type().clone();
        let mut input = vec![1i64; src_ty.dims().map_or(0, |d| d.len())];
        for (i, d) in input.iter_mut().enumerate() {
            for od in &r[i] {
                let o = out[*od as usize];
                if o == Dim::DYNAMIC {
                    *d = Dim::DYNAMIC;
                    break;
                }
                *d *= o;
            }
        }
        let mut dyn_it = dynamic.into_iter();
        let shape: Vec<Ofr> = out.iter().map(|d| if *d == Dim::DYNAMIC { Ofr::V(dyn_it.next().expect("dynamic")) } else { Ofr::C(*d) }).collect();
        rw.set_before(op);
        let cin = tensor_cast(rw, src, Tn::tensor(&input, elem.clone(), Vec::new()));
        let (output_shape, static_output_shape) = ofr_parts(&shape);
        let parts = tensor::ExpandShapeOpParts { src: cin, output_shape, src_ty: rw.ssa().value_type(cin).clone(), output_shape_ty: Type::Index, result: Tn::tensor(&out, elem, Vec::new()) };
        let n = rw.put(tensor::ExpandShapeOp { reassociation: Reshape::attr(&r), static_output_shape }, tensor::ExpandShapeOp::state(parts, Vec::new(), None));
        replace_with_cast(rw, op, n, rt);
        true
    }
}

/// `ExpandWithConstant` (upstream's canonicalization pattern of the name)
/// (`FoldReshapeWithConstant` of an expand)
pub struct ExpandWithConstant;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ExpandWithConstant {
    const NAME: &'static str = "ExpandWithConstant";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ExpandShapeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        reshape_with_constant(rw, op)
    }
}

/// `ExpandWithSplat` (upstream's canonicalization pattern of the name)
/// (`FoldReshapeWithSplat` of an expand)
pub struct ExpandWithSplat;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ExpandWithSplat {
    const NAME: &'static str = "ExpandWithSplat";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ExpandShapeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        reshape_with_splat(rw, op)
    }
}

/// `ExpandWithFromElements` (upstream's canonicalization pattern of the name)
/// (`FoldReshapeWithFromElements` of an expand)
pub struct ExpandWithFromElements;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ExpandWithFromElements {
    const NAME: &'static str = "ExpandWithFromElements";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ExpandShapeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        reshape_with_from_elements(rw, op)
    }
}
