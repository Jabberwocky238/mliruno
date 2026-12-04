//! The transform dialect: its interpreter (TransformInterpreterUtils.cpp, the `apply` loop of
//! TransformInterfaces.cpp) and the `TransformOpInterface` of its own ops (TransformOps.cpp,
//! LinalgTransformOps.cpp's `structured.match`). Ops of other dialects' transform extensions
//! implement the interfaces beside their dialects.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::interfaces::transform_interfaces::{ConversionPatternDescriptorOpInterface, PatternDescriptorOpInterface, TransformOpInterface, TypeConverterBuilderOpInterface};
use mlirformat::interfaces::types::{Diagnosed, Payload, TransformResults, TransformState};
use mlirformat::interfaces::Implementations;
use mlirformat::transform::{ApplyCanonicalizationPatternsOp, ApplyConversionPatternsOp, ApplyPatternsOp, GetResultOp, MatchInterfaceEnum, MatchOp, NamedSequenceOp, YieldOp};
use mlirformat::{Attribute, BlockId, Error, OpId};

use crate::{Body, BodyCx, Dialect, GreedyConfig, PatternSet, Quiet, Rewriter};

type TransformIface = dyn TransformOpInterface<'static, BodyCx>;
type PatternIface = dyn PatternDescriptorOpInterface<'static, BodyCx>;
type ConversionIface = dyn ConversionPatternDescriptorOpInterface<'static, BodyCx>;
type ConverterIface = dyn TypeConverterBuilderOpInterface<'static, BodyCx>;

/// The interfaces of the transform dialect's ops
pub struct TransformDialect;

impl Dialect for TransformDialect {
    fn namespace(&self) -> &str {
        "transform"
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, MatchOp: TransformOpInterface);
        mlirformat::implement!(i, BodyCx, ApplyPatternsOp: TransformOpInterface);
        mlirformat::implement!(i, BodyCx, ApplyConversionPatternsOp: TransformOpInterface);
        mlirformat::implement!(i, BodyCx, GetResultOp: TransformOpInterface);
        mlirformat::implement!(i, BodyCx, ApplyCanonicalizationPatternsOp: PatternDescriptorOpInterface);
        lowerings::implement(i);
        #[cfg(all(feature = "dialect.x86", feature = "dialect.vector", feature = "dialect.scf", feature = "dialect.arith", feature = "dialect.ub"))]
        x86::implement(i);
        #[cfg(all(feature = "dialect.linalg", feature = "dialect.tensor", feature = "dialect.bufferization"))]
        linalg::implement(i);
        #[cfg(all(feature = "dialect.gpu", feature = "dialect.amdgpu", feature = "dialect.vector", feature = "dialect.affine"))]
        gpu::implement(i);
        #[cfg(all(feature = "dialect.gpu", feature = "dialect.scf", feature = "dialect.arith", feature = "dialect.affine", feature = "dialect.math"))]
        gpu_mapping::implement(i);
    }
}

/// Whether `op` is a LinalgOp: a named structured op or `linalg.generic`
fn linalg_op(b: &Body<'_>, op: OpId) -> bool {
    #[cfg(feature = "dialect.linalg")]
    {
        b.implements::<dyn crate::NamedStructured<'static, BodyCx>>(op) || b[op].is::<mlirformat::linalg::Generic>()
    }
    #[cfg(not(feature = "dialect.linalg"))]
    {
        let _ = (b, op);
        false
    }
}

/// A definite failure about `op`
fn definite(op: OpId, message: impl Into<String>) -> Diagnosed {
    Diagnosed::Definite(Some(op), message.into())
}

/// The message of a failure, as `mlir-opt` reports it
fn report(b: &Body<'_>, d: Diagnosed) -> Error {
    match d {
        Diagnosed::Success => Error(String::new()),
        Diagnosed::Silenceable(op, m) | Diagnosed::Definite(op, m) => Error(match op {
            Some(op) => format!("'{}' op {m}", b[op].name()),
            None => m,
        }),
    }
}

impl<'a> Body<'a> {
    /// Drops the erased payload ops from every handle of `state`
    fn prune(&self, state: &mut TransformState<'a>) {
        for p in state.mapping.values_mut() {
            if let Payload::Ops(o) = p {
                o.retain(|x| !self[*x].erased);
            }
        }
    }

    /// Applies the transform ops of `block` in order (`state` binding its arguments); the payload
    /// its `transform.yield` yields
    pub fn apply_transforms(&mut self, block: BlockId, state: &mut TransformState<'a>) -> Result<Vec<Payload<'a>>, Diagnosed> {
        let interfaces = self.ctx.interfaces;
        for op in self.block_ops(block) {
            if let Some(y) = self[op].typed::<YieldOp>() {
                return Ok(y.operands.iter().map(|v| state.payload(*v).cloned().unwrap_or(Payload::Ops(Vec::new()))).collect());
            }
            let o = self[op].op.clone_box();
            let Some(i) = interfaces.implementations.cast::<TransformIface>(&*o) else {
                return Err(definite(op, "is not a transform op this build can apply"));
            };
            let mut results = TransformResults::default();
            let d = {
                let mut quiet = Quiet;
                let mut rw = Rewriter::new(self, &mut quiet);
                i.apply(&mut rw, op, &mut results, state)
            };
            self.prune(state);
            if !d.succeeded() {
                return Err(d);
            }
            for r in self[op].results.to_vec() {
                let p = results.results.remove(&r).unwrap_or(Payload::Ops(Vec::new()));
                state.set(r, p);
            }
        }
        Ok(Vec::new())
    }

    /// The `transform.named_sequence` named `name` in `root`, the first a walk meets
    pub fn named_sequence(&self, root: OpId, name: &str) -> Option<OpId> {
        let mut found = None;
        self.walk(root, &mut |op| {
            if found.is_none()
                && let Some(s) = self[op].typed::<NamedSequenceOp>()
                && matches!(&s.sym_name, Attribute::Str { lit, .. } if &**lit == name)
            {
                found = Some(op);
            }
        });
        found
    }

    /// `transform-interpreter`: applies the named sequence `entry` of `root` to `root`
    pub fn interpret_transforms(&mut self, root: OpId, entry: &str) -> Result<(), Error> {
        let Some(seq) = self.named_sequence(root, entry) else {
            return Err(Error(format!("could not find a nested named sequence with name: {entry}")));
        };
        let region = self[seq].regions()[0];
        let Some(&block) = self[region].blocks.first() else {
            return Err(Error(format!("'transform.named_sequence' op entry point `{entry}` has no body")));
        };
        let mut state = TransformState::default();
        let args = self[block].args.to_vec();
        if let Some(a) = args.first() {
            state.set(*a, Payload::Ops(alloc::vec![root]));
        }
        self.apply_transforms(block, &mut state).map(|_| ()).map_err(|d| report(self, d))
    }
}

/// `transform.structured.match`: the ops nested in the one target op (and it) that have the names,
/// interface, attributes and types asked for
impl<'a> TransformOpInterface<'a, BodyCx> for MatchOp<'a> {
    fn apply(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, results: &mut TransformResults<'a>, state: &mut TransformState<'a>) -> Diagnosed {
        let b = &*rw.body;
        let [root] = state.payload_ops(self.target) else { return definite(op, "requires exactly one target handle") };
        let names: Option<Vec<&str>> = match &self.ops {
            Some(Attribute::Array(a)) => Some(a.iter().filter_map(|n| if let Attribute::Str { lit, .. } = n { Some(&**lit) } else { None }).collect()),
            _ => None,
        };
        let attrs: Vec<(&str, &Attribute<'a>)> = match &self.op_attrs {
            Some(Attribute::Dict(d)) => d.iter().filter(|n| !matches!(&*n.name, "interface" | "ops")).filter_map(|n| Some((&*n.name, n.value.as_ref()?))).collect(),
            _ => Vec::new(),
        };
        let mut wrong_operand_count = false;
        let mut found = Vec::new();
        b.walk_post(*root, &mut |x| {
            let n = &b[x];
            if names.as_ref().is_some_and(|names| !names.contains(&&*n.name())) {
                return;
            }
            let interface = match self.interface {
                None => true,
                Some(MatchInterfaceEnum::LinalgOp) => linalg_op(b, x),
                Some(MatchInterfaceEnum::TilingInterface) => b.implements::<dyn mlirformat::interfaces::tiling_interface::TilingInterface<'static, BodyCx>>(x),
                Some(MatchInterfaceEnum::LoopLikeInterface) => b.implements::<dyn mlirformat::interfaces::loop_like_interface::LoopLikeOpInterface<'static, BodyCx>>(x),
            };
            if !interface || attrs.iter().any(|(k, v)| n.get(k).as_ref() != Some(*v)) {
                return;
            }
            if let Some(Attribute::Type(t)) = &self.filter_result_type
                && (n.results.len() != 1 || b[n.results[0]].ty != *t)
            {
                return;
            }
            if let Some(Attribute::Array(types)) = &self.filter_operand_types {
                let types: Vec<_> = types.iter().filter_map(|t| if let Attribute::Type(t) = t { Some(t) } else { None }).collect();
                let operands = n.operands();
                if let [t] = types[..] {
                    if operands.iter().any(|v| b[*v].ty != *t) {
                        return;
                    }
                } else if types.len() != operands.len() {
                    wrong_operand_count = true;
                    return;
                } else if operands.iter().zip(&types).any(|(v, t)| b[*v].ty != **t) {
                    return;
                }
            }
            found.push(x);
        });
        if wrong_operand_count {
            return definite(op, "If filter_operand_types contains more than a type, then it must contain as much types as the number of operands in the target ops");
        }
        results.set(b[op].results[0], Payload::Ops(found));
        Diagnosed::Success
    }

    fn allows_repeated_handle_operands(&self, _: &Body<'a>, _: OpId) -> bool {
        false
    }
}

/// `transform.apply_patterns`: the patterns its descriptors populate, applied greedily in each
/// target op's regions
impl<'a> TransformOpInterface<'a, BodyCx> for ApplyPatternsOp<'a> {
    fn apply(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, _: &mut TransformResults<'a>, state: &mut TransformState<'a>) -> Diagnosed {
        let interfaces = rw.body.ctx.interfaces;
        let mut patterns = PatternSet::default();
        let descriptors: Vec<OpId> = rw.body[self.patterns].blocks.iter().flat_map(|blk| rw.body.block_ops(*blk)).collect();
        for d in descriptors {
            let o = rw.body[d].op.clone_box();
            let Some(i) = interfaces.implementations.cast::<PatternIface>(&*o) else {
                return definite(d, "is not a pattern descriptor this build knows");
            };
            i.populate_patterns_with_state(rw.body, d, &mut patterns, state);
        }
        let limit = |a: &Option<Attribute<'a>>| a.as_ref().and_then(|a| mlirformat::Const::try_from(a).ok()).and_then(|c| c.as_int()).map(|v| v.signed()).filter(|v| *v >= 0).map(|v| v as u64);
        // -1: the driver's own limit
        let mut config = GreedyConfig::default();
        if let Some(n) = limit(&self.max_iterations) {
            config.max_iterations = Some(n);
        }
        if let Some(n) = limit(&self.max_num_rewrites) {
            config.max_rewrites = Some(n);
        }
        for target in state.payload_ops(self.target).to_vec() {
            for region in rw.body[target].regions() {
                rw.body.apply_greedily(region, &patterns, &config);
                if self.apply_cse {
                    rw.body.cse_region(region);
                }
            }
        }
        let _ = op;
        Diagnosed::Success
    }

    fn allows_repeated_handle_operands(&self, _: &Body<'a>, _: OpId) -> bool {
        false
    }
}

/// The op names or dialect names of an array of strings
fn names<'s>(a: &'s Option<Attribute<'_>>) -> Vec<&'s str> {
    match a {
        Some(Attribute::Array(xs)) => xs.iter().filter_map(|x| if let Attribute::Str { lit, .. } = x { Some(&**lit) } else { None }).collect(),
        _ => Vec::new(),
    }
}

/// `transform.apply_conversion_patterns`: a dialect conversion of each target op with the
/// patterns its descriptors populate, the converter of its default type converter op and the
/// target its legality attributes and descriptors give
impl<'a> TransformOpInterface<'a, BodyCx> for ApplyConversionPatternsOp<'a> {
    fn apply(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, _: &mut TransformResults<'a>, state: &mut TransformState<'a>) -> Diagnosed {
        let interfaces = rw.body.ctx.interfaces;
        let b = &*rw.body;
        let builder = self.default_type_converter_region.first().and_then(|r| b[*r].blocks.first()).and_then(|blk| b.block_ops(*blk).first().copied());
        let mut converter = match builder {
            Some(c) => {
                let o = b[c].op.clone_box();
                match interfaces.implementations.cast::<ConverterIface>(&*o) {
                    Some(i) => i.get_type_converter(b, c),
                    None => return definite(c, "is not a type converter builder this build knows"),
                }
            }
            None => None,
        };
        let mut target = crate::ConversionTarget::default();
        for n in names(&self.legal_ops) {
            target.named_op(n, crate::Action::Legal);
        }
        for n in names(&self.illegal_ops) {
            target.named_op(n, crate::Action::Illegal);
        }
        for d in names(&self.legal_dialects) {
            target.legal_dialect(d);
        }
        for d in names(&self.illegal_dialects) {
            target.illegal_dialect(d);
        }
        let mut collected = crate::ConversionPatterns::default();
        let descriptors: Vec<OpId> = b[self.patterns].blocks.iter().flat_map(|blk| b.block_ops(*blk)).collect();
        for d in descriptors {
            let o = b[d].op.clone_box();
            let Some(i) = interfaces.implementations.cast::<ConversionIface>(&*o) else {
                return definite(d, "is not a conversion pattern descriptor this build knows");
            };
            let Some(tc) = converter.as_deref_mut() else {
                return definite(op, "pattern descriptor does not specify type converter and apply_conversion_patterns op has no default type converter");
            };
            i.populate_conversion_target_rules(b, d, tc, &mut target);
            // the patterns name the default converter: the first of the set they go to
            i.populate_patterns(b, d, tc, &mut collected);
        }
        let mut patterns = crate::ConversionPatterns::default();
        if let Some(tc) = converter.as_deref() {
            patterns.converter(tc);
        }
        patterns.append(collected);
        let mode = if self.partial_conversion { crate::Mode::Partial } else { crate::Mode::Full };
        for t in state.payload_ops(self.target).to_vec() {
            if crate::Converter::new(&target, &patterns, crate::ConversionConfig::default()).apply(rw.body, &[t], mode).is_err() {
                return Diagnosed::Silenceable(Some(op), String::from("dialect conversion failed"));
            }
        }
        Diagnosed::Success
    }

    fn allows_repeated_handle_operands(&self, _: &Body<'a>, _: OpId) -> bool {
        false
    }
}

/// `transform.get_result`: the results at the positions asked for of each target op
impl<'a> TransformOpInterface<'a, BodyCx> for GetResultOp<'a> {
    fn apply(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, results: &mut TransformResults<'a>, state: &mut TransformState<'a>) -> Diagnosed {
        let b = &*rw.body;
        let raw: Vec<i64> = match &self.raw_position_list {
            Attribute::DenseArray { values, .. } => values.iter().filter_map(|v| v.parse().ok()).collect(),
            _ => Vec::new(),
        };
        let mut out = Vec::new();
        for t in state.payload_ops(self.target) {
            let n = b[*t].results.len() as i64;
            let positions: Vec<i64> = if self.is_all {
                (0..n).collect()
            } else if self.is_inverted {
                (0..n).filter(|p| !raw.contains(p)).collect()
            } else {
                raw.iter().map(|p| if *p < 0 { p + n } else { *p }).collect()
            };
            for p in positions {
                if !(0..n).contains(&p) {
                    return Diagnosed::Silenceable(Some(op), String::from("position overflow"));
                }
                out.push(b[*t].results[p as usize]);
            }
        }
        results.set(b[op].results[0], Payload::Values(out));
        Diagnosed::Success
    }

    fn allows_repeated_handle_operands(&self, _: &Body<'a>, _: OpId) -> bool {
        false
    }
}

/// `transform.apply_patterns.canonicalization`: every dialect's canonical patterns
impl<'a> PatternDescriptorOpInterface<'a, BodyCx> for ApplyCanonicalizationPatternsOp<'a> {
    fn populate_patterns(&self, b: &Body<'a>, _: OpId, patterns: &mut PatternSet) {
        patterns.extend_from(crate::canonicalization_patterns());
        for i in b.ctx.interfaces.iter() {
            i.canonicalization_patterns(patterns);
        }
    }

    fn populate_patterns_with_state(&self, b: &Body<'a>, op: OpId, patterns: &mut PatternSet, _: &mut TransformState<'a>) {
        self.populate_patterns(b, op, patterns);
    }
}

mod lowerings;
pub use lowerings::{BuildFn, PopulateFn, TransformLowerings};
#[cfg(all(feature = "dialect.linalg", feature = "dialect.tensor", feature = "dialect.bufferization"))]
mod linalg;
#[cfg(all(feature = "dialect.gpu", feature = "dialect.amdgpu", feature = "dialect.vector", feature = "dialect.affine"))]
mod gpu;
#[cfg(all(feature = "dialect.gpu", feature = "dialect.scf", feature = "dialect.arith", feature = "dialect.affine", feature = "dialect.math"))]
mod gpu_mapping;

/// The X86 extension's pattern descriptors (X86TransformOps.cpp)
#[cfg(all(feature = "dialect.x86", feature = "dialect.vector", feature = "dialect.scf", feature = "dialect.arith", feature = "dialect.ub"))]
mod x86 {
    use mlirformat::interfaces::transform_interfaces::PatternDescriptorOpInterface;
    use mlirformat::interfaces::types::TransformState;
    use mlirformat::interfaces::Implementations;
    use mlirformat::transform::{
        ApplyShuffleVectorFMAOpsPatternsOp, ApplySinkVectorProducerOpsPatternsOp, ApplyVectorContractBF16ToFMAPatternsOp, ApplyVectorContractToAMXDotProductPatternsOp, ApplyVectorContractToFMAPatternsOp,
        ApplyVectorContractToPackedTypeDotProductPatternsOp,
    };
    use mlirformat::OpId;

    use crate::{Body, BodyCx, PatternSet};

    pub(super) fn implement(i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, ApplyShuffleVectorFMAOpsPatternsOp: PatternDescriptorOpInterface);
        mlirformat::implement!(i, BodyCx, ApplySinkVectorProducerOpsPatternsOp: PatternDescriptorOpInterface);
        mlirformat::implement!(i, BodyCx, ApplyVectorContractBF16ToFMAPatternsOp: PatternDescriptorOpInterface);
        mlirformat::implement!(i, BodyCx, ApplyVectorContractToAMXDotProductPatternsOp: PatternDescriptorOpInterface);
        mlirformat::implement!(i, BodyCx, ApplyVectorContractToFMAPatternsOp: PatternDescriptorOpInterface);
        mlirformat::implement!(i, BodyCx, ApplyVectorContractToPackedTypeDotProductPatternsOp: PatternDescriptorOpInterface);
    }

    macro_rules! descriptor {
        ($($op:ident => $patterns:ident),+ $(,)?) => {$(
            impl<'a> PatternDescriptorOpInterface<'a, BodyCx> for $op<'a> {
                fn populate_patterns(&self, _: &Body<'a>, _: OpId, patterns: &mut PatternSet) {
                    crate::$patterns::patterns(patterns);
                }

                fn populate_patterns_with_state(&self, b: &Body<'a>, op: OpId, patterns: &mut PatternSet, _: &mut TransformState<'a>) {
                    self.populate_patterns(b, op, patterns);
                }
            }
        )+};
    }

    descriptor! {
        ApplyShuffleVectorFMAOpsPatternsOp => ShuffleVectorFmaOps,
        ApplySinkVectorProducerOpsPatternsOp => SinkVectorProducerOps,
        ApplyVectorContractBF16ToFMAPatternsOp => VectorContractBf16ToFma,
        ApplyVectorContractToAMXDotProductPatternsOp => VectorContractToAmxDotProduct,
        ApplyVectorContractToFMAPatternsOp => VectorContractToFma,
        ApplyVectorContractToPackedTypeDotProductPatternsOp => VectorContractToPackedTypeDotProduct,
    }
}
