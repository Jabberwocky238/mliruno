//! transform 方言（含各方言的 transform 扩展）自己的结构约束：上游各 `*TransformOps.cpp` / `LinalgMatchOps.cpp` /
//! `TransformOps.cpp` 的手写 `verify()`，写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3）。报错文字同上游（不带 op 名）。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, OpId, RegionId, Type, ValueId};

use crate::{Constraint, SsaCfg};

/// 整数数组（`array<i64: ..>` 或 `[1, 2]`）
fn ints(a: &Attribute<'_>) -> Vec<i64> {
    a.dense_values().or_else(|| a.int_values()).unwrap_or_default()
}

fn opt_ints(a: &Option<Attribute<'_>>) -> Vec<i64> {
    a.as_ref().map(ints).unwrap_or_default()
}

/// 数组属性的元素个数（`[..]`）
fn array_len(a: &Attribute<'_>) -> usize {
    match a {
        Attribute::Array(v) => v.len(),
        _ => ints(a).len(),
    }
}

/// 字符串属性的值
fn text(a: &Option<Attribute<'_>>) -> Option<String> {
    match a {
        Some(Attribute::Str { lit, .. }) => Some(lit.to_string()),
        _ => None,
    }
}

fn on(a: &Option<Attribute<'_>>) -> bool {
    a.as_ref().is_some_and(|x| x.as_bool() != Some(false))
}

/// 上游 `isPermutationVector`
fn is_permutation(v: &[i64]) -> bool {
    let mut seen = alloc::vec![false; v.len()];
    v.iter().all(|&x| x >= 0 && (x as usize) < v.len() && !core::mem::replace(&mut seen[x as usize], true))
}

/// 显示一个 i64 数组（上游打印 `ArrayRef<int64_t>` 的写法）
fn show(v: &[i64]) -> String {
    v.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
}

/// 上游 `verifyTransformMatchDimsOp`（`llvm::unique` 只认相邻的重复）
fn match_dims(raw: &[i64], inverted: bool, all: bool) -> Result<(), String> {
    if all {
        if inverted {
            return Err(String::from("cannot request both 'all' and 'inverted' values in the list"));
        }
        if !raw.is_empty() {
            return Err(String::from("cannot both request 'all' and specific values in the list"));
        }
    }
    if !all && raw.is_empty() {
        return Err(String::from("must request specific values in the list if 'all' is not specified"));
    }
    if raw.windows(2).any(|w| w[0] == w[1]) {
        return Err(String::from("expected the listed values to be unique"));
    }
    Ok(())
}

/// 上游 `verifyInnerTileAlignments`
fn inner_tile_alignments(a: &Option<Attribute<'_>>) -> Result<(), String> {
    for x in opt_ints(a) {
        if !(0..=2).contains(&x) {
            return Err(format!("expected inner_tile_alignments entries to be one of 0 (Unknown), 1 (Multiple) or 2 (Equal), but got {x}"));
        }
    }
    Ok(())
}

/// `transform.get_operand` / `transform.get_result`：`verifyTransformMatchDimsOp`
pub struct MatchDims;

impl Constraint<(&Attribute<'static>, &bool, &bool)> for MatchDims {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (raw, inverted, all): (&Attribute<'static>, &bool, &bool)) -> Result<(), String> {
        match_dims(&ints(raw), *inverted, *all)
    }
}

/// `transform.match.structured.dim`：`MatchStructuredDimOp::verify`
pub struct MatchStructuredDim;

impl Constraint<(&Attribute<'static>, &bool, &bool, &bool, &bool)> for MatchStructuredDim {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (raw, inverted, all, parallel, reduction): (&Attribute<'static>, &bool, &bool, &bool, &bool)) -> Result<(), String> {
        if *parallel && *reduction {
            return Err(String::from("cannot request the same dimension to be both parallel and reduction"));
        }
        match_dims(&ints(raw), *inverted, *all)
    }
}

/// `transform.match.structured.input` / `.init`：`verifyStructuredOperandOp` + `verifyTransformMatchDimsOp`
pub struct MatchStructuredOperand;

impl Constraint<(&Attribute<'static>, &bool, &bool, &bool, &bool, &Option<Type<'static>>)> for MatchStructuredOperand {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (raw, inverted, all, perm, projected, result): (&Attribute<'static>, &bool, &bool, &bool, &bool, &Option<Type<'static>>)) -> Result<(), String> {
        if *perm && *projected {
            return Err(String::from("permutation and projected_permutation are mutually exclusive"));
        }
        let raw = ints(raw);
        if raw.len() > 1 && result.is_some() {
            return Err(String::from("cannot bind multiple inputs/inits to the same value"));
        }
        match_dims(&raw, *inverted, *all)
    }
}

/// 是否句柄类型（`TransformHandleTypeInterface`：`!transform.any_op` / `!transform.op<..>` / `!transform.normalized_op`）
fn is_handle(t: &Type<'_>) -> bool {
    matches!(t, Type::Extended(e) if matches!(&*e.name, "transform.any_op" | "transform.op" | "transform.normalized_op"))
}

/// transform 接口类别（句柄 / 参数 / 值句柄）
fn interface(t: &Type<'_>) -> u8 {
    match t {
        Type::Extended(e) => match &*e.name {
            "transform.any_op" | "transform.op" | "transform.normalized_op" => 1,
            "transform.any_param" | "transform.param" | "transform.affine_map" | "transform.type" => 2,
            "transform.any_value" => 3,
            _ => 0,
        },
        _ => 0,
    }
}

/// `transform.match.structured.result`：`MatchStructuredResultOp::verify`
pub struct MatchStructuredResult;

impl Constraint<(&bool, &bool, &Type<'static>)> for MatchStructuredResult {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (any, single, result): (&bool, &bool, &Type<'static>)) -> Result<(), String> {
        if (*any || *single) ^ is_handle(result) {
            return Err(String::from("expects either the any/single keyword or the type value handle result type"));
        }
        if *any && *single {
            return Err(String::from("'any' and 'single' are mutually exclusive"));
        }
        Ok(())
    }
}

/// `transform.match.structured.body`：`MatchStructuredBodyOp::verify`
pub struct MatchStructuredBody;

impl Constraint<(&Option<Attribute<'static>>, &bool, &bool, &Option<Attribute<'static>>)> for MatchStructuredBody {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (reduction, passthrough, elementwise, contraction): (&Option<Attribute<'static>>, &bool, &bool, &Option<Attribute<'static>>)) -> Result<(), String> {
        let n = usize::from(reduction.is_some()) + usize::from(*passthrough) + usize::from(*elementwise) + usize::from(contraction.is_some());
        if n > 1 {
            return Err(String::from("only one of {reduction_position, passthrough, elementwise, contraction} is allowed"));
        }
        if let Some(c) = contraction
            && array_len(c) != 2
        {
            return Err(String::from("expects contraction to contain two elements"));
        }
        Ok(())
    }
}

/// `transform.structured.interchange`：`InterchangeOp::verify`
pub struct Interchange;

impl Constraint<(&Option<Attribute<'static>>,)> for Interchange {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (perm,): (&Option<Attribute<'static>>,)) -> Result<(), String> {
        let v = opt_ints(perm);
        if !is_permutation(&v) {
            return Err(format!("expects iterator_interchange to be a permutation, found {}", show(&v)));
        }
        Ok(())
    }
}

/// `transform.structured.hoist_pad` / `.build_packing_loop_nest`：转置须是置换
pub struct HoistPadTranspose;

impl Constraint<(&Option<Attribute<'static>>,)> for HoistPadTranspose {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (perm,): (&Option<Attribute<'static>>,)) -> Result<(), String> {
        let v = opt_ints(perm);
        if !is_permutation(&v) {
            return Err(format!("expects transpose to be a permutation, found {}", show(&v)));
        }
        Ok(())
    }
}

/// 两个结果类型须相同（`MultiTileSizesOp` / `ContinuousTileSizesOp`）
pub struct SameResultTypes;

impl Constraint<(&Type<'static>, &Type<'static>)> for SameResultTypes {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (a, b): (&Type<'static>, &Type<'static>)) -> Result<(), String> {
        if a != b {
            return Err(String::from("expects all results type to be the same"));
        }
        Ok(())
    }
}

/// `transform.structured.multitile_sizes`：三个结果类型相同
pub struct MultiTileSizes;

impl Constraint<(&Type<'static>, &Type<'static>, &Type<'static>)> for MultiTileSizes {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (low, high, split): (&Type<'static>, &Type<'static>, &Type<'static>)) -> Result<(), String> {
        if low != high || low != split {
            return Err(String::from("expects all results type to be the same"));
        }
        Ok(())
    }
}

/// `transform.structured.pack_greedily`：`PackGreedilyOp::verify`
pub struct PackGreedily;

impl Constraint<(&Vec<ValueId>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for PackGreedily {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dynamic, statics, next_multiple, order): (&Vec<ValueId>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), String> {
        if !is_permutation(&ints(order)) {
            return Err(String::from("matmul_inner_dims_order is not a valid permutation"));
        }
        let nmo = ints(next_multiple);
        if !nmo.is_empty() {
            let mut dyn_it = dynamic.iter();
            for (s, n) in ints(statics).iter().zip(&nmo) {
                // 动态的大小（kDynamic）不是静态 0
                let is_static_zero = if *s == i64::MIN {
                    let _ = dyn_it.next();
                    false
                } else {
                    *s == 0
                };
                if *n != 0 && !is_static_zero {
                    return Err(String::from("at most one of the packed_size and the padded_sizes_next_multiple_of can be nonzero for the matmul strategy"));
                }
            }
        }
        Ok(())
    }
}

/// `transform.structured.pack_transpose`：`PackTransposeOp::verify`
pub struct PackTranspose;

impl Constraint<(&Option<Attribute<'static>>, &Option<Attribute<'static>>)> for PackTranspose {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (outer, inner): (&Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), String> {
        let (o, i) = (opt_ints(outer), opt_ints(inner));
        if !is_permutation(&i) {
            return Err(String::from("inner_perm is not a valid permutation"));
        }
        if !is_permutation(&o) {
            return Err(String::from("outer_perm is not a valid permutation"));
        }
        if i.is_empty() && o.is_empty() {
            return Err(String::from(" at least one of inner_perm or outer_perm must be specified"));
        }
        Ok(())
    }
}

/// `transform.structured.pad`：`PadOp::verify`
pub struct Pad;

impl Constraint<(&Option<Attribute<'static>>, &Vec<ValueId>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)> for Pad {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dims, dynamic, statics, nofold, transposes, copy_back): (&Option<Attribute<'static>>, &Vec<ValueId>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), String> {
        let nf = opt_ints(nofold);
        if nf.iter().any(|&x| x != 0 && x != 1) {
            return Err(format!("expects nofold_flags to contain booleans (0/1), found {}", nofold.as_ref().map(ToString::to_string).unwrap_or_default()));
        }
        let pd = opt_ints(dims);
        if pd.iter().any(|&x| x < 0) {
            return Err(format!("expects padding_dimensions to contain positive integers, found {}", dims.as_ref().map(ToString::to_string).unwrap_or_default()));
        }
        let multiples = opt_ints(statics).len().max(dynamic.len());
        if multiples != 0 && multiples != pd.len() {
            return Err(String::from("expects as many multiples as padding_dimensions"));
        }
        if let Some(Attribute::Array(ts)) = transposes {
            for t in ts {
                if !is_permutation(&ints(t)) {
                    return Err(format!("expects transpose_paddings to be a permutation, found {t}"));
                }
            }
        }
        if let Some(op) = text(copy_back)
            && !matches!(op.as_str(), "bufferization.materialize_in_destination" | "linalg.copy" | "none")
        {
            return Err(String::from("invalid copy_back_op"));
        }
        Ok(())
    }
}

/// `transform.structured.split`：`SplitOp::verify`（动态 / 静态分割点恰好给一个）
pub struct Split;

impl Constraint<(&Option<ValueId>, &Attribute<'static>)> for Split {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dynamic, statics): (&Option<ValueId>, &Attribute<'static>)) -> Result<(), String> {
        let st = statics.int().map_or(i64::MIN, |v| v as i64) != i64::MIN;
        if st ^ dynamic.is_none() {
            return Err(String::from("expects either a dynamic or a static split point to be provided"));
        }
        Ok(())
    }
}

/// `transform.structured.tile_using_for`：`TileUsingForOp::verify`
pub struct TileUsingFor;

impl Constraint<(&Vec<ValueId>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Vec<Type<'static>>)> for TileUsingFor {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dynamic, statics, scalable, alignments, loops): (&Vec<ValueId>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Vec<Type<'static>>)) -> Result<(), String> {
        let st = opt_ints(statics);
        let sizes = if st.is_empty() { dynamic.len() } else { st.len() };
        let sc = opt_ints(scalable).len();
        if sizes != sc {
            return Err(format!("expected same number of sizes ({sizes}) and scalable sizes ({sc})"));
        }
        let expected = st.len() - st.iter().filter(|&&x| x == 0).count();
        if loops.len() != expected {
            return Err(format!("expected number of loops to tile ({expected}) to match number of `loops` results ({})", loops.len()));
        }
        inner_tile_alignments(alignments)
    }
}

/// `transform.structured.vectorize`：`VectorizeOp::verify`
pub struct Vectorize;

impl Constraint<(&Option<Attribute<'static>>, &Option<Attribute<'static>>)> for Vectorize {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (statics, scalable): (&Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), String> {
        let (a, b) = (opt_ints(statics).len(), opt_ints(scalable).len());
        if a != b {
            return Err(format!("expected same number of vector sizes ({a}) and scalable sizes ({b})"));
        }
        Ok(())
    }
}

/// `transform.structured.fuse_into_containing_op`：`verifyInnerTileAlignments`
pub struct InnerTileAlignments;

impl Constraint<(&Option<Attribute<'static>>,)> for InnerTileAlignments {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (a,): (&Option<Attribute<'static>>,)) -> Result<(), String> {
        inner_tile_alignments(a)
    }
}

/// `transform.structured.bufferize_to_allocation`：`BufferizeToAllocationOp::verify`
pub struct BufferizeToAllocation;

impl Constraint<(&Option<Attribute<'static>>, &Option<Attribute<'static>>)> for BufferizeToAllocation {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (memcpy, alloc): (&Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), String> {
        let memcpy = text(memcpy).unwrap_or_else(|| String::from("bufferization.materialize_in_destination"));
        if !matches!(memcpy.as_str(), "bufferization.materialize_in_destination" | "memref.copy" | "linalg.copy") {
            return Err(String::from("unsupported memcpy op"));
        }
        let alloc = text(alloc).unwrap_or_else(|| String::from("memref.alloc"));
        if !matches!(alloc.as_str(), "memref.alloc" | "memref.alloca") {
            return Err(String::from("unsupported alloc op"));
        }
        Ok(())
    }
}

/// `transform.bufferization.one_shot_bufferize`：`OneShotBufferizeOp::verify`
pub struct OneShotBufferize;

impl Constraint<(&Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)> for OneShotBufferize {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (memcpy, print_conflicts, dump_alias_sets, test_only): (&Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), String> {
        let memcpy = text(memcpy).unwrap_or_else(|| String::from("memref.copy"));
        if !matches!(memcpy.as_str(), "memref.copy" | "linalg.copy") {
            return Err(String::from("unsupported memcpy op"));
        }
        if on(print_conflicts) && !on(test_only) {
            return Err(String::from("'print_conflicts' requires 'test_analysis_only'"));
        }
        if on(dump_alias_sets) && !on(test_only) {
            return Err(String::from("'dump_alias_sets' requires 'test_analysis_only'"));
        }
        Ok(())
    }
}

/// `transform.affine.simplify_bounded_affine_ops`：上下界个数同受界的值
pub struct SimplifyBoundedAffineOps;

impl Constraint<(&Vec<ValueId>, &Attribute<'static>, &Attribute<'static>)> for SimplifyBoundedAffineOps {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (bounded, lower, upper): (&Vec<ValueId>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), String> {
        let (n, l, u) = (bounded.len(), array_len(lower), array_len(upper));
        if l != n {
            return Err(format!("incorrect number of lower bounds, expected {n} but found {l}"));
        }
        if u != n {
            return Err(format!("incorrect number of upper bounds, expected {n} but found {u}"));
        }
        Ok(())
    }
}

/// `transform.affine.super_vectorize`：`SuperVectorizeOp::verify`
pub struct SuperVectorize;

impl Constraint<(&Attribute<'static>, &Option<Attribute<'static>>)> for SuperVectorize {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (sizes, pattern): (&Attribute<'static>, &Option<Attribute<'static>>)) -> Result<(), String> {
        if let Some(p) = pattern
            && array_len(p) != array_len(sizes)
        {
            return Err(String::from("fastest varying pattern specified with different size than the vector size"));
        }
        Ok(())
    }
}

/// `transform.gpu.map_forall_to_blocks`：`MapForallToBlocks::verify`
pub struct GridDims;

impl Constraint<(&Option<Attribute<'static>>,)> for GridDims {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dims,): (&Option<Attribute<'static>>,)) -> Result<(), String> {
        let n = opt_ints(dims).len();
        if n != 0 && n != 3 {
            return Err(String::from("transform requires empty or size-3 grid_dims"));
        }
        Ok(())
    }
}

/// `transform.tune.knob`：`KnobOp::verify`（`selected` 须是 `options` 数组里的一项）
pub struct Knob;

impl Constraint<(&Attribute<'static>, &Option<Attribute<'static>>)> for Knob {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (options, selected): (&Attribute<'static>, &Option<Attribute<'static>>)) -> Result<(), String> {
        if let (Some(s), Attribute::Array(opts)) = (selected, options)
            && !opts.iter().any(|o| o == s)
        {
            return Err(String::from("provided `selected` attribute is not an element of `options` array of attributes"));
        }
        Ok(())
    }
}

/// `transform.foreach_match`：`ForeachMatchOp::verify`
pub struct ForeachMatch;

impl Constraint<(&Attribute<'static>, &Attribute<'static>)> for ForeachMatch {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (matchers, actions): (&Attribute<'static>, &Attribute<'static>)) -> Result<(), String> {
        let (m, a) = (array_len(matchers), array_len(actions));
        if m != a {
            return Err(String::from("expected the same number of matchers and actions"));
        }
        if m == 0 {
            return Err(String::from("expected at least one match/action pair"));
        }
        Ok(())
    }
}

/// `transform.split_handle`：`SplitHandleOp::verify`
pub struct SplitHandle;

impl Constraint<(&ValueId, &Option<Attribute<'static>>, &Vec<Type<'static>>)> for SplitHandle {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (handle, overflow, results): (&ValueId, &Option<Attribute<'static>>, &Vec<Type<'static>>)) -> Result<(), String> {
        if let Some(o) = overflow.as_ref().and_then(|a| a.int().ok())
            && !(o >= 0 && (o as usize) < results.len())
        {
            return Err(String::from("overflow_result is not a valid result index"));
        }
        let h = interface(ssa.value(*handle).ty());
        if results.iter().any(|r| interface(r) != h) {
            return Err(String::from("expects result types to implement the same transform interface as the operand type"));
        }
        Ok(())
    }
}

/// `transform.num_associations`：结果参数类型须接受 `0 : i64`（各参数类型的 `checkPayload`）
pub struct NumAssociations;

impl Constraint<(&Type<'static>,)> for NumAssociations {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (num,): (&Type<'static>,)) -> Result<(), String> {
        let Type::Extended(e) = num else { return Ok(()) };
        match &*e.name {
            "transform.param" => {
                let inner = e.body.as_deref().unwrap_or("").trim().trim_start_matches('<').trim_end_matches('>').trim();
                if inner != "i64" {
                    return Err(format!("expected the type of the parameter attribute (i64) to match the parameter type ({inner})"));
                }
                Ok(())
            }
            "transform.affine_map" => Err(String::from("expected affine map attribute, got 0 : i64")),
            "transform.type" => Err(String::from("expected type attribute, got 0 : i64")),
            _ => Ok(()),
        }
    }
}

/// `transform.apply_registered_pass`：`ApplyRegisteredPassOp::verify`（选项里的 `#transform.param_operand<index = k>`
/// 与动态选项一一对应）
pub struct ApplyRegisteredPass;

impl Constraint<(&Option<Attribute<'static>>, &Vec<ValueId>)> for ApplyRegisteredPass {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (options, dynamic): (&Option<Attribute<'static>>, &Vec<ValueId>)) -> Result<(), String> {
        let n = dynamic.len();
        let mut used = alloc::vec![false; n];
        let t = options.as_ref().map(ToString::to_string).unwrap_or_default();
        let mut at = 0;
        while let Some(i) = t[at..].find("#transform.param_operand") {
            let i = at + i;
            let rest = &t[i..];
            let idx = rest.find("index").and_then(|k| rest[k..].split('=').nth(1)).and_then(|v| v.trim().split(|c: char| !c.is_ascii_digit() && c != '-').next()).and_then(|v| v.parse::<i64>().ok());
            if let Some(k) = idx {
                if k < 0 || k as usize >= n {
                    return Err(format!("dynamic option index {k} is out of bounds for the number of dynamic options: {n}"));
                }
                if core::mem::replace(&mut used[k as usize], true) {
                    return Err(format!("dynamic option index {k} is already used in options"));
                }
            }
            at = i + 1;
        }
        if used.iter().any(|u| !u) {
            return Err(String::from("a param operand does not have a corresponding param_operand attr in the options dict"));
        }
        Ok(())
    }
}

/// `!transform.op<"名字">` 是否就是这个 op 名（上游 `Transform_ConcreteOpType<名字>`）
fn concrete(ty: &Type<'_>, name: &str) -> bool {
    matches!(ty, Type::Extended(e) if &*e.name == "transform.op" && e.body.as_deref().is_some_and(|b| b.trim().trim_start_matches('<').trim_end_matches('>').trim().trim_matches('"') == name))
}

/// ODS `Transform_ConcreteOpType<"linalg.pack">`
#[allow(non_camel_case_types)]
pub struct Transform_LinalgPackOp;

impl crate::TypeConstraint for Transform_LinalgPackOp {
    fn holds(ty: &Type<'_>) -> bool {
        concrete(ty, "linalg.pack")
    }
    fn summary() -> String {
        String::from("Transform IR handle to linalg.pack operations")
    }
}

/// ODS `Transform_ConcreteOpType<"tensor.pad">`
#[allow(non_camel_case_types)]
pub struct Transform_TensorPadOp;

impl crate::TypeConstraint for Transform_TensorPadOp {
    fn holds(ty: &Type<'_>) -> bool {
        concrete(ty, "tensor.pad")
    }
    fn summary() -> String {
        String::from("Transform IR handle to tensor.pad operations")
    }
}

/// ODS `Transform_ConcreteOpType<"tensor.expand_shape">`
#[allow(non_camel_case_types)]
pub struct Transform_TensorExpandShapeOp;

impl crate::TypeConstraint for Transform_TensorExpandShapeOp {
    fn holds(ty: &Type<'_>) -> bool {
        concrete(ty, "tensor.expand_shape")
    }
    fn summary() -> String {
        String::from("Transform IR handle to tensor.expand_shape operations")
    }
}

/// ODS `Transform_ConcreteOpType<"linalg.transpose">`
#[allow(non_camel_case_types)]
pub struct Transform_LinalgTransposeOp;

impl crate::TypeConstraint for Transform_LinalgTransposeOp {
    fn holds(ty: &Type<'_>) -> bool {
        concrete(ty, "linalg.transpose")
    }
    fn summary() -> String {
        String::from("Transform IR handle to linalg.transpose operations")
    }
}

/// ODS `Transform_ConcreteOpType<"linalg.unpack">`
#[allow(non_camel_case_types)]
pub struct Transform_LinalgUnpackOp;

impl crate::TypeConstraint for Transform_LinalgUnpackOp {
    fn holds(ty: &Type<'_>) -> bool {
        concrete(ty, "linalg.unpack")
    }
    fn summary() -> String {
        String::from("Transform IR handle to linalg.unpack operations")
    }
}

/// ODS `Transform_ConcreteOpType<"tensor.empty">`
#[allow(non_camel_case_types)]
pub struct Transform_TensorEmptyOp;

impl crate::TypeConstraint for Transform_TensorEmptyOp {
    fn holds(ty: &Type<'_>) -> bool {
        concrete(ty, "tensor.empty")
    }
    fn summary() -> String {
        String::from("Transform IR handle to tensor.empty operations")
    }
}

/// ODS `Transform_ConcreteOpType<"tensor.collapse_shape">`
#[allow(non_camel_case_types)]
pub struct Transform_TensorCollapseShapeOp;

impl crate::TypeConstraint for Transform_TensorCollapseShapeOp {
    fn holds(ty: &Type<'_>) -> bool {
        concrete(ty, "tensor.collapse_shape")
    }
    fn summary() -> String {
        String::from("Transform IR handle to tensor.collapse_shape operations")
    }
}

/// ODS `Transform_ConcreteOpType<"tensor.extract_slice">`
#[allow(non_camel_case_types)]
pub struct Transform_TensorExtractSliceOp;

impl crate::TypeConstraint for Transform_TensorExtractSliceOp {
    fn holds(ty: &Type<'_>) -> bool {
        concrete(ty, "tensor.extract_slice")
    }
    fn summary() -> String {
        String::from("Transform IR handle to tensor.extract_slice operations")
    }
}

/// ODS `Transform_ConcreteOpType<"linalg.copy">`
#[allow(non_camel_case_types)]
pub struct Transform_LinalgCopyOp;

impl crate::TypeConstraint for Transform_LinalgCopyOp {
    fn holds(ty: &Type<'_>) -> bool {
        concrete(ty, "linalg.copy")
    }
    fn summary() -> String {
        String::from("Transform IR handle to linalg.copy operations")
    }
}

/// ODS `Transform_ConcreteOpType<"bufferization.alloc_tensor">`
#[allow(non_camel_case_types)]
pub struct Transform_BufferizationAllocTensorOp;

impl crate::TypeConstraint for Transform_BufferizationAllocTensorOp {
    fn holds(ty: &Type<'_>) -> bool {
        concrete(ty, "bufferization.alloc_tensor")
    }
    fn summary() -> String {
        String::from("Transform IR handle to bufferization.alloc_tensor operations")
    }
}

/// ODS `Transform_AnyHandleType`
#[allow(non_camel_case_types)]
pub struct Transform_AnyHandleType;

impl crate::TypeConstraint for Transform_AnyHandleType {
    fn holds(ty: &Type<'_>) -> bool {
        matches!(interface(ty), 1 | 3)
    }
    fn summary() -> String {
        String::from("any transform handle")
    }
}

/// ODS `TransformAnyHandleOrParam`（可变个数时 summary 前面加 `variadic of `，由公共代码加）
#[allow(non_camel_case_types)]
pub struct Transform_AnyHandleOrParam;

impl crate::TypeConstraint for Transform_AnyHandleOrParam {
    fn holds(ty: &Type<'_>) -> bool {
        interface(ty) != 0
    }
    fn summary() -> String {
        String::from("any transform handle or parameter")
    }
}

/// 属性 `name` 是字符串（`StrAttr`）
fn str_attr(name: &str, a: &Attribute<'_>) -> Result<(), String> {
    if matches!(a, Attribute::Str { .. }) { Ok(()) } else { Err(format!("attribute '{name}' failed to satisfy constraint: string attribute")) }
}

/// 属性 `name` 是 64 位无符号性整数（`I64Attr`）
fn i64_attr(name: &str, a: &Attribute<'_>) -> Result<(), String> {
    match a {
        Attribute::Int { ty, .. } if ty.as_ref().is_none_or(|t| t.int_width() == Some((64, mlircontext::Signedness::Signless))) => Ok(()),
        _ => Err(format!("attribute '{name}' failed to satisfy constraint: 64-bit signless integer attribute")),
    }
}

/// 属性 `name` 是符号引用（`SymbolRefAttr`）
fn symbol_attr(name: &str, a: &Attribute<'_>) -> Result<(), String> {
    if matches!(a, Attribute::SymbolRef(_)) { Ok(()) } else { Err(format!("attribute '{name}' failed to satisfy constraint: symbol reference attribute")) }
}

/// `transform.apply_conversion_patterns.gpu.gpu_to_rocdl`：`chipset` 是 `StrAttr`
pub struct GpuToRocdlAttrs;

impl Constraint<(&Attribute<'static>,)> for GpuToRocdlAttrs {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (chipset,): (&Attribute<'static>,)) -> Result<(), String> {
        str_attr("chipset", chipset)
    }
}

/// `transform.apply_patterns.gpu.unroll_vectors_subgroup_mma`：`m` / `n` / `k` 是 `I64Attr`
pub struct UnrollSubgroupMmaAttrs;

impl Constraint<(&Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for UnrollSubgroupMmaAttrs {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (m, n, k): (&Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), String> {
        i64_attr("m", m)?;
        i64_attr("n", n)?;
        i64_attr("k", k)
    }
}

/// `transform.apply_patterns.vector.lower_step`：`index_bitwidth` 是 `I64Attr`
pub struct LowerStepAttrs;

impl Constraint<(&Attribute<'static>,)> for LowerStepAttrs {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (w,): (&Attribute<'static>,)) -> Result<(), String> {
        i64_attr("index_bitwidth", w)
    }
}

/// `transform.pdl_match`：`pattern_name` 是 `SymbolRefAttr`
pub struct PdlMatchAttrs;

impl Constraint<(&Attribute<'static>,)> for PdlMatchAttrs {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (p,): (&Attribute<'static>,)) -> Result<(), String> {
        symbol_attr("pattern_name", p)
    }
}

/// `transform.debug.emit_remark_at`：`message` 是 `StrAttr`
pub struct EmitRemarkAtAttrs;

impl Constraint<(&Attribute<'static>,)> for EmitRemarkAtAttrs {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (m,): (&Attribute<'static>,)) -> Result<(), String> {
        str_attr("message", m)
    }
}

/// `transform.include`：`target` 是 `SymbolRefAttr`
pub struct IncludeAttrs;

impl Constraint<(&Attribute<'static>,)> for IncludeAttrs {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (t,): (&Attribute<'static>,)) -> Result<(), String> {
        symbol_attr("target", t)
    }
}

/// `transform.apply_conversion_patterns.dialect_to_llvm`：`dialect_name` 是 `StrAttr`；上游 `verify()` 查方言是否已加载、
/// 是否实现 `ConvertToLLVMPatternInterface`，那是上下文里的事实，格式层不知道，只查属性
pub struct DialectToLlvmAttrs;

impl Constraint<(&Attribute<'static>,)> for DialectToLlvmAttrs {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (d,): (&Attribute<'static>,)) -> Result<(), String> {
        str_attr("dialect_name", d)
    }
}

/// 是否 transform op（近似上游 `TransformOpInterface`：transform 方言及各扩展的 op）
fn transform_op(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    ssa.op(o).name().starts_with("transform.")
}

/// `transform.named_sequence`：`verifyNamedSequenceOp`（"消耗"标注的检查要接口信息，不在格式层）
pub struct NamedSequence;

impl Constraint<(&Type<'static>, &RegionId)> for NamedSequence {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (function_type, body): (&Type<'static>, &RegionId)) -> Result<(), String> {
        if let Some(p) = ssa.op(op).parent_op()
            && ssa.op(p).name() == "builtin.module"
            && ssa.op(p).data().prop_or_attr("transform.with_named_sequence").is_none()
        {
            return Err(String::from("expects the parent symbol table to have the 'transform.with_named_sequence' attribute"));
        }
        let mut up = ssa.op(op).parent_op();
        while let Some(p) = up {
            if transform_op(ssa, p) {
                return Err(String::from("cannot be defined inside another transform op"));
            }
            up = ssa.op(p).parent_op();
        }
        let Some(&entry) = ssa.region(*body).blocks().first() else { return Ok(()) };
        let ops: Vec<OpId> = ssa.block(entry).ops().collect();
        let Some((&term, rest)) = ops.split_last() else { return Err(String::from("expected a non-empty body block")) };
        if rest.iter().any(|&c| !transform_op(ssa, c)) {
            return Err(String::from("expected children ops to implement TransformOpInterface"));
        }
        if ssa.op(term).name() != "transform.yield" {
            return Err(String::from("expected 'transform.yield' as terminator"));
        }
        let Type::Function(f) = function_type else { return Ok(()) };
        let operands = ssa.op(term).operands();
        if operands.len() != f.results.len() {
            return Err(String::from("expected terminator to have as many operands as the parent op has results"));
        }
        for (i, (&v, r)) in operands.iter().zip(&f.results).enumerate() {
            let t = ssa.value(v).ty();
            if t != r {
                return Err(format!("the type of the terminator operand #{i} must match the type of the corresponding parent op result ({t} vs {r})"));
            }
        }
        Ok(())
    }
}

/// `transform.with_pdl_patterns`：`WithPDLPatternsOp::verify`
pub struct WithPdlPatterns;

impl Constraint<(&RegionId,)> for WithPdlPatterns {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (body,): (&RegionId,)) -> Result<(), String> {
        let top_level = |o: OpId| matches!(ssa.op(o).name(), "transform.sequence" | "transform.alternatives" | "transform.with_pdl_patterns");
        let mut found = false;
        if let Some(&entry) = ssa.region(*body).blocks().first() {
            for o in ssa.block(entry).ops() {
                if ssa.op(o).name() == "pdl.pattern" {
                    continue;
                }
                if top_level(o) {
                    if found {
                        return Err(String::from("expects only one non-pattern op in its body"));
                    }
                    found = true;
                    continue;
                }
                return Err(String::from("expects only pattern and top-level transform ops in its body"));
            }
        }
        let mut up = ssa.op(op).parent_op();
        while let Some(p) = up {
            if ssa.op(p).name() == "transform.with_pdl_patterns" {
                return Err(String::from("cannot be nested"));
            }
            up = ssa.op(p).parent_op();
        }
        if !found {
            return Err(String::from("expects at least one non-pattern op"));
        }
        Ok(())
    }
}
