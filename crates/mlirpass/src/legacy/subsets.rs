//! `SubsetOpInterface` and its extraction and insertion halves (SubsetOpInterface.cpp,
//! Tensor's SubsetInsertionOpInterfaceImpl.cpp, BufferizationOps.cpp), and the slice comparisons
//! their defaults make (`ValueBoundsConstraintSet::areEquivalentSlices`, `areOverlappingSlices`):
//! here on the offsets, sizes and strides as sums of SSA values times constants, plus a constant

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use mlirformat::interfaces::subset_op_interface::{SubsetExtractionOpInterface, SubsetInsertionOpInterface, SubsetOpInterface};
use mlirformat::interfaces::types::{HyperrectangularSlice, Ofr, Operand};
use mlirformat::interfaces::Implementations;
use mlirformat::{arith, Error, Str};

use crate::{Body, BodyCx, OpId, Rewriter, ValueId};

/// `c + Σ k·v`
#[derive(Debug, Clone, PartialEq, Default)]
struct Linear {
    terms: BTreeMap<ValueId, i64>,
    c: i64,
}

impl Linear {
    fn add(mut self, o: &Self, k: i64) -> Option<Self> {
        self.c = self.c.checked_add(o.c.checked_mul(k)?)?;
        for (v, n) in &o.terms {
            let e = self.terms.entry(*v).or_default();
            *e = e.checked_add(n.checked_mul(k)?)?;
            if *e == 0 {
                self.terms.remove(v);
            }
        }
        Some(self)
    }

    fn scale(&self, k: i64) -> Option<Self> {
        Self::default().add(self, k)
    }

    fn constant(&self) -> Option<i64> {
        self.terms.is_empty().then_some(self.c)
    }
}

impl Body<'_> {
    /// `o` as a [`Linear`], through constants, `arith.addi`, `arith.subi` and `arith.muli` by a
    /// constant
    fn linear(&self, o: Ofr, depth: u32) -> Option<Linear> {
        let v = match o {
            Ofr::C(c) => return Some(Linear { c, ..Linear::default() }),
            Ofr::V(v) => v,
        };
        if let Some(c) = self.const_index(v) {
            return Some(Linear { c, ..Linear::default() });
        }
        let leaf = Linear { terms: BTreeMap::from([(v, 1)]), c: 0 };
        let Some(def) = self.def_op(v).filter(|_| depth > 0) else { return Some(leaf) };
        let lin = |x: ValueId| self.linear(Ofr::V(x), depth - 1);
        if let Some(a) = self[def].typed::<arith::AddI>() {
            return lin(a.lhs)?.add(&lin(a.rhs)?, 1);
        }
        if let Some(s) = self[def].typed::<arith::SubI>() {
            return lin(s.lhs)?.add(&lin(s.rhs)?, -1);
        }
        if let Some(m) = self[def].typed::<arith::MulI>() {
            let (l, r) = (lin(m.lhs)?, lin(m.rhs)?);
            return match (l.constant(), r.constant()) {
                (Some(k), _) => r.scale(k),
                (_, Some(k)) => l.scale(k),
                _ => Some(leaf),
            };
        }
        Some(leaf)
    }

    /// Whether `a` and `b` are equal; `None` if that cannot be told
    fn ofr_equal(&self, a: Ofr, b: Ofr) -> Option<bool> {
        let d = self.linear(a, 8)?.add(&self.linear(b, 8)?, -1)?;
        d.constant().map(|c| c == 0)
    }

    /// `areEquivalentSlices`
    pub fn equivalent_slices(&self, x: &HyperrectangularSlice, y: &HyperrectangularSlice) -> Option<bool> {
        let lists = [(&x.offsets, &y.offsets), (&x.sizes, &y.sizes), (&x.strides, &y.strides)];
        for (l, r) in lists {
            for (a, b) in l.iter().zip(r) {
                if !self.ofr_equal(*a, *b)? {
                    return Some(false);
                }
            }
        }
        Some(true)
    }

    /// `areOverlappingSlices`: not if, in a dimension, one ends (`offset + size·stride`) at or
    /// before the other begins
    pub fn overlapping_slices(&self, x: &HyperrectangularSlice, y: &HyperrectangularSlice) -> Option<bool> {
        let mut unknown = false;
        for i in 0..x.offsets.len() {
            for (s, t) in [(x, y), (y, x)] {
                let end = (|| {
                    let size = self.linear(s.sizes[i], 8)?;
                    let stride = self.linear(s.strides[i], 8)?;
                    let product = match (size.constant(), stride.constant()) {
                        (Some(k), _) => stride.scale(k)?,
                        (_, Some(k)) => size.scale(k)?,
                        _ => return None,
                    };
                    self.linear(s.offsets[i], 8)?.add(&product, 1)?.add(&self.linear(t.offsets[i], 8)?, -1)?.constant()
                })();
                match end {
                    Some(d) if d <= 0 => return Some(false),
                    Some(_) => {}
                    None => unknown = true,
                }
            }
        }
        (!unknown).then_some(true)
    }

    /// `getTensorContainer`: an insertion's destination, an extraction's source
    pub fn tensor_container(&self, op: OpId) -> Option<ValueId> {
        let (o, k) = match self.iface::<dyn SubsetInsertionOpInterface<'static, BodyCx>>(op) {
            Some(i) => i.get_destination_operand(self, op),
            None => self.iface::<dyn SubsetExtractionOpInterface<'static, BodyCx>>(op)?.get_source_operand(self, op),
        };
        Some(self[o].operands()[k])
    }

    fn accessed_slice(&self, op: OpId) -> Option<HyperrectangularSlice> {
        self.iface::<dyn SubsetOpInterface<'static, BodyCx>>(op)?.get_accessed_hyperrectangular_slice(self, op).ok()
    }

    /// `defaultOperatesOnEquivalentSubset` (`overlap` false) and `defaultOperatesOnDisjointSubset`
    fn default_subset_relation(&self, op: OpId, candidate: OpId, equivalent: &dyn Fn(ValueId, ValueId) -> bool, disjoint: bool) -> bool {
        let (Some(slice), Some(other)) = (self.accessed_slice(op), self.accessed_slice(candidate)) else { return false };
        let (Some(a), Some(b)) = (self.tensor_container(op), self.tensor_container(candidate)) else { return false };
        if !equivalent(a, b) {
            return false;
        }
        if disjoint {
            self.overlapping_slices(&slice, &other) == Some(false)
        } else {
            self.equivalent_slices(&slice, &other) == Some(true)
        }
    }

    /// `defaultIsEquivalentSubset`: `candidate` is an extraction of the subset `op` inserts
    fn default_is_equivalent_subset(&self, op: OpId, candidate: ValueId, equivalent: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
        let Some(def) = self.def_op(candidate) else { return false };
        if self.iface::<dyn SubsetExtractionOpInterface<'static, BodyCx>>(def).is_none() {
            return false;
        }
        self.default_subset_relation(op, def, equivalent, false)
    }
}

/// Puts `op` at `rw`'s insertion point, at `loc` if given; its first result
#[cfg(any(feature = "dialect.tensor", feature = "dialect.bufferization"))]
fn emit_located<'a, O: mlirformat::Op<'a>>(rw: &mut Rewriter<'_, 'a>, op: O, loc: Option<Str<'a>>) -> ValueId {
    let at = rw.emit(op);
    if loc.is_some() {
        rw.body[at].set_loc(loc);
    }
    rw.body[at].results[0]
}

#[cfg(feature = "dialect.tensor")]
mod tensor_slices {
    use super::*;
    use mlirformat::tensor::{ExtractSliceOp, InsertSliceOp, ParallelInsertSliceOp};

    /// `ExtractSliceOpSubsetOpInterface`, `InsertSliceLikeOpSubsetOpInterface`: the slice of
    /// the op's offsets, sizes and strides
    macro_rules! slice_subset {
        ($($op:ident),+) => {$(
            impl<'a> SubsetOpInterface<'a, BodyCx> for $op<'a> {
                fn operates_on_equivalent_subset(&self, b: &Body<'a>, op: OpId, candidate: OpId, equivalent: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
                    b.default_subset_relation(op, candidate, equivalent, false)
                }

                fn operates_on_disjoint_subset(&self, b: &Body<'a>, op: OpId, candidate: OpId, equivalent: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
                    b.default_subset_relation(op, candidate, equivalent, true)
                }

                fn get_accessed_hyperrectangular_slice(&self, b: &Body<'a>, op: OpId) -> Result<HyperrectangularSlice, Error> {
                    let [offsets, sizes, strides] = b.slice_lists(op);
                    Ok(HyperrectangularSlice { offsets, sizes, strides })
                }
            }
        )+};
    }

    slice_subset!(ExtractSliceOp, InsertSliceOp, ParallelInsertSliceOp);

    impl<'a> SubsetExtractionOpInterface<'a, BodyCx> for ExtractSliceOp<'a> {
        fn get_source_operand(&self, _: &Body<'a>, op: OpId) -> Operand {
            (op, 0)
        }
    }

    /// `InsertSliceLikeOpSubsetInsertionOpInterface`: the extraction is a `tensor.extract_slice`
    /// of the destination at the same offsets, sizes and strides
    macro_rules! insert_slice_like {
        ($($op:ident),+) => {$(
            impl<'a> SubsetInsertionOpInterface<'a, BodyCx> for $op<'a> {
                fn get_source_operand(&self, _: &Body<'a>, op: OpId) -> Operand {
                    (op, 0)
                }

                fn get_destination_operand(&self, _: &Body<'a>, op: OpId) -> Operand {
                    (op, 1)
                }

                fn get_updated_destination(&self, b: &Body<'a>, op: OpId) -> ValueId {
                    b[op].results[0]
                }

                fn is_equivalent_subset(&self, b: &Body<'a>, op: OpId, candidate: ValueId, equivalent: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
                    b.default_is_equivalent_subset(op, candidate, equivalent)
                }

                fn build_subset_extraction(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, loc: Option<Str<'a>>) -> Option<ValueId> {
                    let e = ExtractSliceOp {
                        source: self.dest,
                        offsets: self.offsets.clone(),
                        sizes: self.sizes.clone(),
                        strides: self.strides.clone(),
                        static_offsets: self.static_offsets.clone(),
                        static_sizes: self.static_sizes.clone(),
                        static_strides: self.static_strides.clone(),
                        source_ty: rw.body[self.dest].ty.clone(),
                        result: self.source_ty.clone(),
                        ..Default::default()
                    };
                    let _ = op;
                    Some(emit_located(rw, e, loc))
                }

                fn get_values_needed_to_build_subset_extraction(&self, _: &Body<'a>, _: OpId) -> Vec<ValueId> {
                    self.offsets.iter().chain(&self.sizes).chain(&self.strides).copied().chain([self.dest]).collect()
                }
            }
        )+};
    }

    insert_slice_like!(InsertSliceOp, ParallelInsertSliceOp);

    pub(crate) fn implement(i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, ExtractSliceOp: SubsetOpInterface, SubsetExtractionOpInterface);
        mlirformat::implement!(i, BodyCx, InsertSliceOp: SubsetOpInterface, SubsetInsertionOpInterface);
        mlirformat::implement!(i, BodyCx, ParallelInsertSliceOp: SubsetOpInterface, SubsetInsertionOpInterface);
    }
}

#[cfg(feature = "dialect.tensor")]
pub(crate) use tensor_slices::implement as implement_tensor_subsets;

#[cfg(feature = "dialect.bufferization")]
mod materialize {
    use super::*;
    use mlirformat::bufferization::ToTensorOp;
    use mlirformat::bufferization_hand::MaterializeInDestination;
    use mlirformat::{Shaped, ShapedKind, Type};

    /// MaterializeInDestinationOp's: the subset is all of the destination, related to no other
    impl<'a> SubsetOpInterface<'a, BodyCx> for MaterializeInDestination<'a> {
        fn operates_on_equivalent_subset(&self, _: &Body<'a>, _: OpId, _: OpId, _: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
            false
        }

        fn operates_on_disjoint_subset(&self, _: &Body<'a>, _: OpId, _: OpId, _: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
            false
        }

        fn get_accessed_hyperrectangular_slice(&self, _: &Body<'a>, _: OpId) -> Result<HyperrectangularSlice, Error> {
            Err(Error("bufferization.materialize_in_destination accesses no hyperrectangular slice".into()))
        }
    }

    impl<'a> SubsetInsertionOpInterface<'a, BodyCx> for MaterializeInDestination<'a> {
        fn get_source_operand(&self, _: &Body<'a>, op: OpId) -> Operand {
            (op, 0)
        }

        fn get_destination_operand(&self, _: &Body<'a>, op: OpId) -> Operand {
            (op, 1)
        }

        fn get_updated_destination(&self, b: &Body<'a>, op: OpId) -> ValueId {
            b[op].results[0]
        }

        fn is_equivalent_subset(&self, _: &Body<'a>, _: OpId, candidate: ValueId, equivalent: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
            equivalent(self.dest, candidate)
        }

        /// The destination itself if a tensor; for a `restrict` memref, a `restrict` (and
        /// writable as the op is) `bufferization.to_tensor` of it, the op losing `restrict`
        fn build_subset_extraction(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, loc: Option<Str<'a>>) -> Option<ValueId> {
            let dest_ty = rw.body[self.dest].ty.clone();
            if crate::bufferize::is_tensor_type(&dest_ty) {
                return Some(self.dest);
            }
            if !self.restrict {
                return None;
            }
            if let Some(m) = rw.body[op].typed_mut::<MaterializeInDestination>() {
                m.restrict = false;
            }
            // `memref::getTensorTypeFromMemRefType`: the shape and element type, no layout or space
            let Type::Shaped(m) = &dest_ty else { return None };
            let tensor = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Tensor, shape: m.shape.clone(), elem: m.elem.clone(), extras: Vec::new() }));
            Some(emit_located(rw, ToTensorOp { buffer: self.dest, buffer_ty: dest_ty, result: tensor, restrict: true, writable: self.writable, ..Default::default() }, loc))
        }

        fn get_values_needed_to_build_subset_extraction(&self, _: &Body<'a>, _: OpId) -> Vec<ValueId> {
            alloc::vec![self.dest]
        }
    }

    pub(crate) fn implement(i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, MaterializeInDestination: SubsetOpInterface, SubsetInsertionOpInterface);
    }
}

#[cfg(feature = "dialect.bufferization")]
pub(crate) use materialize::implement as implement_materialize_subsets;

#[cfg(feature = "dialect.linalg")]
mod linalg_copy {
    use super::*;
    use mlirformat::linalg_hand::Copy;

    /// `LinalgCopyOpSubsetOpInterface`: the same subset as a copy into an equivalent output
    impl<'a> SubsetOpInterface<'a, BodyCx> for Copy<'a> {
        fn operates_on_equivalent_subset(&self, b: &Body<'a>, _: OpId, candidate: OpId, equivalent: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
            match (b[candidate].typed::<Copy>(), self.outputs.first()) {
                (Some(other), Some(out)) => other.outputs.first().is_some_and(|o| equivalent(*out, *o)),
                _ => false,
            }
        }

        fn operates_on_disjoint_subset(&self, _: &Body<'a>, _: OpId, _: OpId, _: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
            false
        }

        fn get_accessed_hyperrectangular_slice(&self, _: &Body<'a>, _: OpId) -> Result<HyperrectangularSlice, Error> {
            Err(Error("linalg.copy accesses no hyperrectangular slice".into()))
        }
    }

    /// `LinalgCopyOpInterface`: inserts its input into all of its output
    impl<'a> SubsetInsertionOpInterface<'a, BodyCx> for Copy<'a> {
        fn get_source_operand(&self, _: &Body<'a>, op: OpId) -> Operand {
            (op, 0)
        }

        fn get_destination_operand(&self, _: &Body<'a>, op: OpId) -> Operand {
            (op, self.inputs.len())
        }

        fn get_updated_destination(&self, b: &Body<'a>, op: OpId) -> ValueId {
            b[op].results[0]
        }

        fn is_equivalent_subset(&self, _: &Body<'a>, _: OpId, candidate: ValueId, equivalent: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
            self.outputs.first().is_some_and(|o| equivalent(candidate, *o))
        }

        fn build_subset_extraction(&self, _: &mut Rewriter<'_, 'a>, _: OpId, _: Option<Str<'a>>) -> Option<ValueId> {
            self.outputs.first().copied()
        }

        fn get_values_needed_to_build_subset_extraction(&self, _: &Body<'a>, _: OpId) -> Vec<ValueId> {
            self.outputs.first().copied().into_iter().collect()
        }
    }

    pub(crate) fn implement(i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, Copy: SubsetOpInterface, SubsetInsertionOpInterface);
    }
}

#[cfg(feature = "dialect.linalg")]
pub(crate) use linalg_copy::implement as implement_linalg_subsets;

#[cfg(feature = "dialect.vector")]
mod transfers {
    use super::*;
    use mlirformat::interfaces::destination_style_op_interface::DestinationStyleOpInterface;
    use mlirformat::vector::{TransferReadOp, TransferWriteOp};
    use mlirformat::{AffineExpr, AffineMap, Attribute, Type};

    /// `getTransferChunkAccessed`: in each dimension of the source, the most elements a vector
    /// dimension mapped to it accesses (1 when none is)
    fn chunk(map: &Attribute<'_>, vector: &Type<'_>) -> Option<Vec<i64>> {
        let map = AffineMap::try_from(map).ok()?;
        let shape = match vector {
            Type::Shaped(s) => s.dims()?,
            _ => return None,
        };
        let mut sizes = alloc::vec![1i64; map.dims as usize];
        for (e, n) in map.results.iter().zip(shape) {
            match e {
                AffineExpr::Const(_) => {}
                AffineExpr::Dim(d) => sizes[*d as usize] = sizes[*d as usize].max(n),
                _ => return None,
            }
        }
        Some(sizes)
    }

    /// `XferOpSubsetOpInterface`: the slice at the transfer's indices of the chunk it accesses,
    /// of unit strides
    fn slice(indices: &[ValueId], map: &Attribute<'_>, vector: &Type<'_>) -> Result<HyperrectangularSlice, Error> {
        let sizes = chunk(map, vector).ok_or_else(|| Error("a transfer of no known chunk".into()))?;
        Ok(HyperrectangularSlice { offsets: indices.iter().map(|v| Ofr::V(*v)).collect(), strides: alloc::vec![Ofr::C(1); sizes.len()], sizes: sizes.into_iter().map(Ofr::C).collect() })
    }

    impl<'a> SubsetOpInterface<'a, BodyCx> for TransferReadOp<'a> {
        fn operates_on_equivalent_subset(&self, b: &Body<'a>, op: OpId, candidate: OpId, equivalent: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
            b.default_subset_relation(op, candidate, equivalent, false)
        }

        fn operates_on_disjoint_subset(&self, b: &Body<'a>, op: OpId, candidate: OpId, equivalent: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
            b.default_subset_relation(op, candidate, equivalent, true)
        }

        fn get_accessed_hyperrectangular_slice(&self, _: &Body<'a>, _: OpId) -> Result<HyperrectangularSlice, Error> {
            slice(&self.indices, &self.permutation_map, &self.vector)
        }
    }

    impl<'a> SubsetOpInterface<'a, BodyCx> for TransferWriteOp<'a> {
        fn operates_on_equivalent_subset(&self, b: &Body<'a>, op: OpId, candidate: OpId, equivalent: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
            b.default_subset_relation(op, candidate, equivalent, false)
        }

        fn operates_on_disjoint_subset(&self, b: &Body<'a>, op: OpId, candidate: OpId, equivalent: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
            b.default_subset_relation(op, candidate, equivalent, true)
        }

        fn get_accessed_hyperrectangular_slice(&self, _: &Body<'a>, _: OpId) -> Result<HyperrectangularSlice, Error> {
            slice(&self.indices, &self.permutation_map, &self.value_to_store_ty)
        }
    }

    /// `TransferReadOpSubsetExtractionOpInterface`: it extracts from its base
    impl<'a> SubsetExtractionOpInterface<'a, BodyCx> for TransferReadOp<'a> {
        fn get_source_operand(&self, _: &Body<'a>, op: OpId) -> Operand {
            (op, 0)
        }
    }

    /// `TransferWriteOpSubsetInsertionOpInterface`: it inserts the value it stores into its base
    impl<'a> SubsetInsertionOpInterface<'a, BodyCx> for TransferWriteOp<'a> {
        fn get_source_operand(&self, _: &Body<'a>, op: OpId) -> Operand {
            (op, 0)
        }

        fn get_destination_operand(&self, _: &Body<'a>, op: OpId) -> Operand {
            (op, 1)
        }

        /// The tensor it results in (the base itself when it writes to a memref)
        fn get_updated_destination(&self, b: &Body<'a>, op: OpId) -> ValueId {
            b[op].results.first().copied().unwrap_or(self.base)
        }

        fn is_equivalent_subset(&self, b: &Body<'a>, op: OpId, candidate: ValueId, equivalent: &dyn Fn(ValueId, ValueId) -> bool) -> bool {
            b.default_is_equivalent_subset(op, candidate, equivalent)
        }

        fn build_subset_extraction(&self, _: &mut Rewriter<'_, 'a>, _: OpId, _: Option<Str<'a>>) -> Option<ValueId> {
            None
        }

        fn get_values_needed_to_build_subset_extraction(&self, _: &Body<'a>, _: OpId) -> Vec<ValueId> {
            Vec::new()
        }
    }

    /// TransferWriteOp's `DestinationStyleOpInterface`: its base is its init
    impl<'a> DestinationStyleOpInterface<'a, BodyCx> for TransferWriteOp<'a> {
        fn get_dps_inits_mutable(&self, _: &Body<'a>, op: OpId) -> Vec<Operand> {
            alloc::vec![(op, 1)]
        }
    }

    pub(crate) fn implement(i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, TransferReadOp: SubsetOpInterface, SubsetExtractionOpInterface);
        mlirformat::implement!(i, BodyCx, TransferWriteOp: SubsetOpInterface, SubsetInsertionOpInterface, DestinationStyleOpInterface);
    }
}

#[cfg(feature = "dialect.vector")]
pub(crate) use transfers::implement as implement_vector_subsets;
