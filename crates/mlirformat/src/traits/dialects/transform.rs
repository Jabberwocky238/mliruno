//! transform 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `LinalgMatchOps.cpp`、`TransformOps.cpp`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context, Ty, TypeData};

use crate::{Body, Const, Constraint, Printer};

/// 整数数组（`array<i64: ..>` 或 `[1, 2]`）
fn ints(ctx: &Context, a: Attr) -> Vec<i64> {
    Const::ints_of(ctx, a).unwrap_or_default()
}

fn opt_ints(ctx: &Context, a: &Option<Attr>) -> Vec<i64> {
    a.map(|a| ints(ctx, a)).unwrap_or_default()
}

/// 数组属性的元素个数（`[..]`）
fn array_len(ctx: &Context, a: Attr) -> usize {
    match ctx.attr_data(a) {
        AttrData::Array(v) => v.len(),
        _ => ints(ctx, a).len(),
    }
}

/// 字符串属性的值
fn text<'t>(ctx: &'t Context, a: &Option<Attr>) -> Option<&'t str> {
    Body::str(ctx, (*a)?)
}

fn on(ctx: &Context, a: &Option<Attr>) -> bool {
    a.is_some_and(|x| ctx.attr_data(x).as_bool() != Some(false))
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
fn inner_tile_alignments(ctx: &Context, a: &Option<Attr>) -> Result<(), String> {
    for x in opt_ints(ctx, a) {
        if !(0..=2).contains(&x) {
            return Err(format!("expected inner_tile_alignments entries to be one of 0 (Unknown), 1 (Multiple) or 2 (Equal), but got {x}"));
        }
    }
    Ok(())
}

/// `transform.get_operand` / `transform.get_result`：`verifyTransformMatchDimsOp`
pub struct MatchDims;

impl Constraint<(&Attr, &bool, &bool)> for MatchDims {
    fn check(ctx: &Context, (raw, inverted, all): (&Attr, &bool, &bool)) -> Result<(), String> {
        match_dims(&ints(ctx, *raw), *inverted, *all)
    }
}

/// `transform.match.structured.dim`：`MatchStructuredDimOp::verify`
pub struct MatchStructuredDim;

impl Constraint<(&Attr, &bool, &bool, &bool, &bool)> for MatchStructuredDim {
    fn check(ctx: &Context, (raw, inverted, all, parallel, reduction): (&Attr, &bool, &bool, &bool, &bool)) -> Result<(), String> {
        if *parallel && *reduction {
            return Err(String::from("cannot request the same dimension to be both parallel and reduction"));
        }
        match_dims(&ints(ctx, *raw), *inverted, *all)
    }
}

/// `transform.match.structured.input` / `.init`：`verifyStructuredOperandOp` + `verifyTransformMatchDimsOp`
pub struct MatchStructuredOperand;

impl Constraint<(&Attr, &bool, &bool, &bool, &bool, Option<Ty>)> for MatchStructuredOperand {
    fn check(ctx: &Context, (raw, inverted, all, perm, projected, result): (&Attr, &bool, &bool, &bool, &bool, Option<Ty>)) -> Result<(), String> {
        if *perm && *projected {
            return Err(String::from("permutation and projected_permutation are mutually exclusive"));
        }
        let raw = ints(ctx, *raw);
        if raw.len() > 1 && result.is_some() {
            return Err(String::from("cannot bind multiple inputs/inits to the same value"));
        }
        match_dims(&raw, *inverted, *all)
    }
}

/// 是否句柄类型（`TransformHandleTypeInterface`：`!transform.any_op` / `!transform.op<..>` / `!transform.normalized_op`）
fn is_handle(ctx: &Context, t: Ty) -> bool {
    matches!(Body::name_ty(ctx, t), Some("transform.any_op" | "transform.op" | "transform.normalized_op"))
}

/// transform 接口类别（句柄 / 参数 / 值句柄）
fn interface(ctx: &Context, t: Ty) -> u8 {
    match ctx.ty_data(t) {
        TypeData::Extended { name, .. } => match ctx.sym_str(*name) {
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

impl Constraint<(&bool, &bool, Ty)> for MatchStructuredResult {
    fn check(ctx: &Context, (any, single, result): (&bool, &bool, Ty)) -> Result<(), String> {
        if (*any || *single) ^ is_handle(ctx, result) {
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

impl Constraint<(&Option<Attr>, &bool, &bool, &Option<Attr>)> for MatchStructuredBody {
    fn check(ctx: &Context, (reduction, passthrough, elementwise, contraction): (&Option<Attr>, &bool, &bool, &Option<Attr>)) -> Result<(), String> {
        let n = usize::from(reduction.is_some()) + usize::from(*passthrough) + usize::from(*elementwise) + usize::from(contraction.is_some());
        if n > 1 {
            return Err(String::from("only one of {\"reduction_position\", \"passthrough\", \"elementwise\", \"contraction\"} is allowed"));
        }
        if contraction.is_some_and(|c| array_len(ctx, c) != 2) {
            return Err(String::from("expects contraction to contain two elements"));
        }
        Ok(())
    }
}

/// `transform.structured.interchange`：`InterchangeOp::verify`
pub struct Interchange;

impl Constraint<(&Option<Attr>,)> for Interchange {
    fn check(ctx: &Context, (perm,): (&Option<Attr>,)) -> Result<(), String> {
        let v = opt_ints(ctx, perm);
        if !is_permutation(&v) {
            return Err(format!("expects iterator_interchange to be a permutation, found {}", show(&v)));
        }
        Ok(())
    }
}

/// `transform.structured.hoist_pad` / `.build_packing_loop_nest`：转置须是置换
pub struct HoistPadTranspose;

impl Constraint<(&Option<Attr>,)> for HoistPadTranspose {
    fn check(ctx: &Context, (perm,): (&Option<Attr>,)) -> Result<(), String> {
        let v = opt_ints(ctx, perm);
        if !is_permutation(&v) {
            return Err(format!("expects transpose to be a permutation, found {}", show(&v)));
        }
        Ok(())
    }
}

/// 两个结果类型须相同（`MultiTileSizesOp` / `ContinuousTileSizesOp`）
pub struct SameResultTypes;

impl Constraint<(Ty, Ty)> for SameResultTypes {
    fn check(_: &Context, (a, b): (Ty, Ty)) -> Result<(), String> {
        if a != b {
            return Err(String::from("expects all results type to be the same"));
        }
        Ok(())
    }
}

/// `transform.structured.multitile_sizes`：三个结果类型相同
pub struct MultiTileSizes;

impl Constraint<(Ty, Ty, Ty)> for MultiTileSizes {
    fn check(_: &Context, (low, high, split): (Ty, Ty, Ty)) -> Result<(), String> {
        if low != high || low != split {
            return Err(String::from("expects all results type to be the same"));
        }
        Ok(())
    }
}

/// `transform.structured.pack_greedily`：`PackGreedilyOp::verify`
pub struct PackGreedily;

impl Constraint<(&[Ty], &Attr, &Attr, &Attr)> for PackGreedily {
    fn check(ctx: &Context, (dynamic, statics, next_multiple, order): (&[Ty], &Attr, &Attr, &Attr)) -> Result<(), String> {
        if !is_permutation(&ints(ctx, *order)) {
            return Err(String::from("matmul_inner_dims_order is not a valid permutation"));
        }
        let nmo = ints(ctx, *next_multiple);
        if !nmo.is_empty() {
            let mut dyn_it = dynamic.iter();
            for (s, n) in ints(ctx, *statics).iter().zip(&nmo) {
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

impl Constraint<(&Option<Attr>, &Option<Attr>)> for PackTranspose {
    fn check(ctx: &Context, (outer, inner): (&Option<Attr>, &Option<Attr>)) -> Result<(), String> {
        let (o, i) = (opt_ints(ctx, outer), opt_ints(ctx, inner));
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
pub struct TransformPad;

impl Constraint<(&Option<Attr>, &[Ty], &Option<Attr>, &Option<Attr>, &Option<Attr>, &Option<Attr>)> for TransformPad {
    fn check(ctx: &Context, (dims, dynamic, statics, nofold, transposes, copy_back): (&Option<Attr>, &[Ty], &Option<Attr>, &Option<Attr>, &Option<Attr>, &Option<Attr>)) -> Result<(), String> {
        let nf = opt_ints(ctx, nofold);
        if nf.iter().any(|&x| x != 0 && x != 1) {
            return Err(format!("expects nofold_flags to contain booleans (0/1), found {}", nofold.map(|a| Printer::attr_text(ctx, a)).unwrap_or_default()));
        }
        let pd = opt_ints(ctx, dims);
        if pd.iter().any(|&x| x < 0) {
            return Err(format!("expects padding_dimensions to contain positive integers, found {}", dims.map(|a| Printer::attr_text(ctx, a)).unwrap_or_default()));
        }
        let multiples = opt_ints(ctx, statics).len().max(dynamic.len());
        if multiples != 0 && multiples != pd.len() {
            return Err(String::from("expects as many multiples as padding_dimensions"));
        }
        if let Some(ts) = transposes.and_then(|a| Body::array(ctx, a)) {
            for &t in ts {
                if !is_permutation(&ints(ctx, t)) {
                    return Err(format!("expects transpose_paddings to be a permutation, found {}", Printer::attr_text(ctx, t)));
                }
            }
        }
        if let Some(op) = text(ctx, copy_back)
            && !matches!(op, "bufferization.materialize_in_destination" | "linalg.copy" | "none")
        {
            return Err(String::from("invalid copy_back_op"));
        }
        Ok(())
    }
}

/// `transform.structured.split`：`SplitOp::verify`（动态 / 静态分割点恰好给一个）
pub struct Split;

impl Constraint<(Option<Ty>, &Attr)> for Split {
    fn check(ctx: &Context, (dynamic, statics): (Option<Ty>, &Attr)) -> Result<(), String> {
        let st = ctx.attr_data(*statics).as_i64().unwrap_or(i64::MIN) != i64::MIN;
        if st ^ dynamic.is_none() {
            return Err(String::from("expects either a dynamic or a static split point to be provided"));
        }
        Ok(())
    }
}

/// `transform.structured.tile_using_for`：`TileUsingForOp::verify`
pub struct TileUsingFor;

impl Constraint<(&[Ty], &Option<Attr>, &Option<Attr>, &Option<Attr>, &[Ty])> for TileUsingFor {
    fn check(ctx: &Context, (dynamic, statics, scalable, alignments, loops): (&[Ty], &Option<Attr>, &Option<Attr>, &Option<Attr>, &[Ty])) -> Result<(), String> {
        let st = opt_ints(ctx, statics);
        let sizes = if st.is_empty() { dynamic.len() } else { st.len() };
        let sc = opt_ints(ctx, scalable).len();
        if sizes != sc {
            return Err(format!("expected same number of sizes ({sizes}) and scalable sizes ({sc})"));
        }
        let expected = st.len() - st.iter().filter(|&&x| x == 0).count();
        if loops.len() != expected {
            return Err(format!("expected number of loops to tile ({expected}) to match number of `loops` results ({})", loops.len()));
        }
        inner_tile_alignments(ctx, alignments)
    }
}

/// `transform.structured.vectorize`：`VectorizeOp::verify`
pub struct Vectorize;

impl Constraint<(&Option<Attr>, &Option<Attr>)> for Vectorize {
    fn check(ctx: &Context, (statics, scalable): (&Option<Attr>, &Option<Attr>)) -> Result<(), String> {
        let (a, b) = (opt_ints(ctx, statics).len(), opt_ints(ctx, scalable).len());
        if a != b {
            return Err(format!("expected same number of vector sizes ({a}) and scalable sizes ({b})"));
        }
        Ok(())
    }
}

/// `transform.structured.fuse_into_containing_op`：`verifyInnerTileAlignments`
pub struct InnerTileAlignments;

impl Constraint<(&Option<Attr>,)> for InnerTileAlignments {
    fn check(ctx: &Context, (a,): (&Option<Attr>,)) -> Result<(), String> {
        inner_tile_alignments(ctx, a)
    }
}

/// `transform.structured.bufferize_to_allocation`：`BufferizeToAllocationOp::verify`
pub struct BufferizeToAllocation;

impl Constraint<(&Option<Attr>, &Option<Attr>)> for BufferizeToAllocation {
    fn check(ctx: &Context, (memcpy, alloc): (&Option<Attr>, &Option<Attr>)) -> Result<(), String> {
        let memcpy = text(ctx, memcpy).unwrap_or("bufferization.materialize_in_destination");
        if !matches!(memcpy, "bufferization.materialize_in_destination" | "memref.copy" | "linalg.copy") {
            return Err(String::from("unsupported memcpy op"));
        }
        let alloc = text(ctx, alloc).unwrap_or("memref.alloc");
        if !matches!(alloc, "memref.alloc" | "memref.alloca") {
            return Err(String::from("unsupported alloc op"));
        }
        Ok(())
    }
}

/// `transform.bufferization.one_shot_bufferize`：`OneShotBufferizeOp::verify`
pub struct OneShotBufferize;

impl Constraint<(&Option<Attr>, &Option<Attr>, &Option<Attr>, &Option<Attr>)> for OneShotBufferize {
    fn check(ctx: &Context, (memcpy, print_conflicts, dump_alias_sets, test_only): (&Option<Attr>, &Option<Attr>, &Option<Attr>, &Option<Attr>)) -> Result<(), String> {
        let memcpy = text(ctx, memcpy).unwrap_or("memref.copy");
        if !matches!(memcpy, "memref.copy" | "linalg.copy") {
            return Err(String::from("unsupported memcpy op"));
        }
        if on(ctx, print_conflicts) && !on(ctx, test_only) {
            return Err(String::from("'print_conflicts' requires 'test_analysis_only'"));
        }
        if on(ctx, dump_alias_sets) && !on(ctx, test_only) {
            return Err(String::from("'dump_alias_sets' requires 'test_analysis_only'"));
        }
        Ok(())
    }
}

/// `transform.affine.simplify_bounded_affine_ops`：上下界个数同受界的值
pub struct SimplifyBoundedAffineOps;

impl Constraint<(&[Ty], &Attr, &Attr)> for SimplifyBoundedAffineOps {
    fn check(ctx: &Context, (bounded, lower, upper): (&[Ty], &Attr, &Attr)) -> Result<(), String> {
        let (n, l, u) = (bounded.len(), array_len(ctx, *lower), array_len(ctx, *upper));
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

impl Constraint<(&Attr, &Option<Attr>)> for SuperVectorize {
    fn check(ctx: &Context, (sizes, pattern): (&Attr, &Option<Attr>)) -> Result<(), String> {
        if pattern.is_some_and(|p| array_len(ctx, p) != array_len(ctx, *sizes)) {
            return Err(String::from("fastest varying pattern specified with different size than the vector size"));
        }
        Ok(())
    }
}

/// `transform.gpu.map_forall_to_blocks`：`MapForallToBlocks::verify`
pub struct GridDims;

impl Constraint<(&Option<Attr>,)> for GridDims {
    fn check(ctx: &Context, (dims,): (&Option<Attr>,)) -> Result<(), String> {
        let n = opt_ints(ctx, dims).len();
        if n != 0 && n != 3 {
            return Err(String::from("transform requires empty or size-3 grid_dims"));
        }
        Ok(())
    }
}

/// `transform.tune.knob`：`KnobOp::verify`（`selected` 须是 `options` 数组里的一项）
pub struct Knob;

impl Constraint<(&Attr, &Option<Attr>)> for Knob {
    fn check(ctx: &Context, (options, selected): (&Attr, &Option<Attr>)) -> Result<(), String> {
        if let (Some(s), Some(opts)) = (selected, Body::array(ctx, *options))
            && !opts.contains(s)
        {
            return Err(String::from("provided `selected` attribute is not an element of `options` array of attributes"));
        }
        Ok(())
    }
}

/// `transform.foreach_match`：`ForeachMatchOp::verify`
pub struct ForeachMatch;

impl Constraint<(&Attr, &Attr)> for ForeachMatch {
    fn check(ctx: &Context, (matchers, actions): (&Attr, &Attr)) -> Result<(), String> {
        let (m, a) = (array_len(ctx, *matchers), array_len(ctx, *actions));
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

impl Constraint<(Ty, &Option<Attr>, &[Ty])> for SplitHandle {
    fn check(ctx: &Context, (handle, overflow, results): (Ty, &Option<Attr>, &[Ty])) -> Result<(), String> {
        if let Some(o) = overflow.and_then(|a| ctx.attr_data(a).as_i64())
            && !(o >= 0 && (o as usize) < results.len())
        {
            return Err(String::from("overflow_result is not a valid result index"));
        }
        let h = interface(ctx, handle);
        if results.iter().any(|r| interface(ctx, *r) != h) {
            return Err(String::from("expects result types to implement the same transform interface as the operand type"));
        }
        Ok(())
    }
}

/// `transform.num_associations`：结果参数类型须接受 `0 : i64`（各参数类型的 `checkPayload`）
pub struct NumAssociations;

impl Constraint<(Ty,)> for NumAssociations {
    fn check(ctx: &Context, (num,): (Ty,)) -> Result<(), String> {
        match Body::name_ty(ctx, num) {
            Some("transform.param") => {
                let inner = Body::text_ty(ctx, num).unwrap_or_default().trim().trim_start_matches('<').trim_end_matches('>').trim();
                if inner != "i64" {
                    return Err(format!("expected the type of the parameter attribute ('i64') to match the parameter type ('{inner}')"));
                }
                Ok(())
            }
            Some("transform.affine_map") => Err(String::from("expected affine map attribute, got 0 : i64")),
            Some("transform.type") => Err(String::from("expected type attribute, got 0 : i64")),
            _ => Ok(()),
        }
    }
}

/// `transform.apply_registered_pass`：`ApplyRegisteredPassOp::verify`（选项里的 `#transform.param_operand<index = k>`
/// 与动态选项一一对应）
pub struct ApplyRegisteredPass;

impl Constraint<(&Option<Attr>, &[Ty])> for ApplyRegisteredPass {
    fn check(ctx: &Context, (options, dynamic): (&Option<Attr>, &[Ty])) -> Result<(), String> {
        let n = dynamic.len();
        let mut used = alloc::vec![false; n];
        let t = options.map(|a| Printer::attr_text(ctx, a)).unwrap_or_default();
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
fn concrete(ctx: &Context, ty: Ty, name: &str) -> bool {
    Body::of_ty(ctx, ty, "transform.op").is_some_and(|b| b.trim().trim_start_matches('<').trim_end_matches('>').trim().trim_matches('"') == name)
}

/// ODS `Transform_ConcreteOpType<"linalg.pack">`
#[allow(non_camel_case_types)]
pub struct Transform_LinalgPackOp;

impl crate::TypeConstraint for Transform_LinalgPackOp {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        concrete(ctx, ty, "linalg.pack")
    }
    fn summary() -> String {
        String::from("Transform IR handle to linalg.pack operations")
    }
}

/// ODS `Transform_ConcreteOpType<"tensor.pad">`
#[allow(non_camel_case_types)]
pub struct Transform_TensorPadOp;

impl crate::TypeConstraint for Transform_TensorPadOp {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        concrete(ctx, ty, "tensor.pad")
    }
    fn summary() -> String {
        String::from("Transform IR handle to tensor.pad operations")
    }
}

/// ODS `Transform_ConcreteOpType<"tensor.expand_shape">`
#[allow(non_camel_case_types)]
pub struct Transform_TensorExpandShapeOp;

impl crate::TypeConstraint for Transform_TensorExpandShapeOp {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        concrete(ctx, ty, "tensor.expand_shape")
    }
    fn summary() -> String {
        String::from("Transform IR handle to tensor.expand_shape operations")
    }
}

/// ODS `Transform_ConcreteOpType<"linalg.transpose">`
#[allow(non_camel_case_types)]
pub struct Transform_LinalgTransposeOp;

impl crate::TypeConstraint for Transform_LinalgTransposeOp {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        concrete(ctx, ty, "linalg.transpose")
    }
    fn summary() -> String {
        String::from("Transform IR handle to linalg.transpose operations")
    }
}

/// ODS `Transform_ConcreteOpType<"linalg.unpack">`
#[allow(non_camel_case_types)]
pub struct Transform_LinalgUnpackOp;

impl crate::TypeConstraint for Transform_LinalgUnpackOp {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        concrete(ctx, ty, "linalg.unpack")
    }
    fn summary() -> String {
        String::from("Transform IR handle to linalg.unpack operations")
    }
}

/// ODS `Transform_ConcreteOpType<"tensor.empty">`
#[allow(non_camel_case_types)]
pub struct Transform_TensorEmptyOp;

impl crate::TypeConstraint for Transform_TensorEmptyOp {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        concrete(ctx, ty, "tensor.empty")
    }
    fn summary() -> String {
        String::from("Transform IR handle to tensor.empty operations")
    }
}

/// ODS `Transform_ConcreteOpType<"tensor.collapse_shape">`
#[allow(non_camel_case_types)]
pub struct Transform_TensorCollapseShapeOp;

impl crate::TypeConstraint for Transform_TensorCollapseShapeOp {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        concrete(ctx, ty, "tensor.collapse_shape")
    }
    fn summary() -> String {
        String::from("Transform IR handle to tensor.collapse_shape operations")
    }
}

/// ODS `Transform_ConcreteOpType<"tensor.extract_slice">`
#[allow(non_camel_case_types)]
pub struct Transform_TensorExtractSliceOp;

impl crate::TypeConstraint for Transform_TensorExtractSliceOp {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        concrete(ctx, ty, "tensor.extract_slice")
    }
    fn summary() -> String {
        String::from("Transform IR handle to tensor.extract_slice operations")
    }
}

/// ODS `Transform_ConcreteOpType<"linalg.copy">`
#[allow(non_camel_case_types)]
pub struct Transform_LinalgCopyOp;

impl crate::TypeConstraint for Transform_LinalgCopyOp {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        concrete(ctx, ty, "linalg.copy")
    }
    fn summary() -> String {
        String::from("Transform IR handle to linalg.copy operations")
    }
}

/// ODS `Transform_ConcreteOpType<"bufferization.alloc_tensor">`
#[allow(non_camel_case_types)]
pub struct Transform_BufferizationAllocTensorOp;

impl crate::TypeConstraint for Transform_BufferizationAllocTensorOp {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        concrete(ctx, ty, "bufferization.alloc_tensor")
    }
    fn summary() -> String {
        String::from("Transform IR handle to bufferization.alloc_tensor operations")
    }
}

/// ODS `Transform_AnyHandleType`
#[allow(non_camel_case_types)]
pub struct Transform_AnyHandleType;

impl crate::TypeConstraint for Transform_AnyHandleType {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        matches!(interface(ctx, ty), 1 | 3)
    }
    fn summary() -> String {
        String::from("any transform handle")
    }
}

/// ODS `TransformAnyHandleOrParam`（可变个数时 summary 前面加 `variadic of `，由公共代码加）
#[allow(non_camel_case_types)]
pub struct Transform_AnyHandleOrParam;

impl crate::TypeConstraint for Transform_AnyHandleOrParam {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        interface(ctx, ty) != 0
    }
    fn summary() -> String {
        String::from("any transform handle or parameter")
    }
}
