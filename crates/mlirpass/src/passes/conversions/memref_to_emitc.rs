//! `MemRefToEmitC`：memref 方言 → emitc 方言（MLIR 的 `-convert-memref-to-emitc`，`MemRefToEmitC.cpp`）。
//!
//! 静态形状、恒等布局的 memref 转成 `!emitc.array<..>`（秩 0 的转成 `!emitc.ptr<..>`）。`alloca` 是局部变量；
//! `alloc` / `dealloc` 调 `malloc`（有对齐时 `aligned_alloc`）/ `free`，得到的是指针，读写时按行主序算线性下标；
//! `copy` 调 `memcpy`（秩 0 的直接读出写入）；`global` / `get_global` 是 emitc 的全局变量。用到的库函数在模块开头
//! 补 `emitc.include`（`lower-to-cpp` 时为 C++ 头文件）。

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, OpId, Sym, Ty, TypeData, ValueId};
use mlirformat::Const;
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::{emitc, memref};
use mlircontext::{At, StaticSingleAssignment};

use super::emitc_lower::{EmitcTypes, emitc_type, size_t};
use super::{Build, Cast, Lowering};
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// memref → emitc
pub struct MemRefToEmitC {
    lowering: Lowering,
    lower_to_cpp: bool,
}

impl Default for MemRefToEmitC {
    fn default() -> Self {
        Self::with(EmitcTypes::default(), false)
    }
}

impl MemRefToEmitC {
    pub fn new() -> Self {
        Self::default()
    }

    /// 选项 `lower-to-cpp`：补的头文件用 C++ 的（`cstdlib`、`cstring`）
    pub fn lower_to_cpp(self, on: bool) -> Self {
        Self { lower_to_cpp: on, ..self }
    }

    fn with(types: EmitcTypes, lower_to_cpp: bool) -> Self {
        let mut t = RuleTable::new();
        add_rules(&mut t, types);
        Self { lowering: Lowering::new(t, &["memref"]).target("emitc"), lower_to_cpp }
    }

    /// 转换规则表：外部扩展在这里登记自己的规则
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        self.lowering.rules_mut()
    }

    /// 转换后补 `emitc.include`（同上游 `ConvertMemRefToEmitCPass` 的收尾）
    fn add_includes(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, lower_to_cpp: bool) {
        let Some(&r) = ssa.op(op).regions().first() else { return };
        let Some(&body) = ssa.region(r).blocks().first() else { return };
        let mut have: Vec<String> = ssa.op(op).preorder().filter_map(|o| ssa.op(o).get::<emitc::IncludeOp>()).filter(|i| i.is_standard_include).map(|i| i.include).collect();
        let calls: Vec<String> = ssa.op(op).preorder().filter_map(|o| ssa.op(o).get::<emitc::CallOpaqueOp>()).map(|c| c.callee).collect();
        let first = ssa.block(body).first_op();
        let mut b = Build::new(ssa, cx.dialects());
        for callee in calls {
            let header = match (callee.as_str(), lower_to_cpp) {
                ("aligned_alloc" | "free" | "malloc", true) => "cstdlib",
                ("aligned_alloc" | "free" | "malloc", false) => "stdlib.h",
                ("memcpy", true) => "cstring",
                ("memcpy", false) => "string.h",
                _ => continue,
            };
            if have.iter().any(|h| h == header) {
                continue;
            }
            have.push(String::from(header));
            let at = first.map_or(At::End(body), At::Before);
            b.op(&emitc::IncludeOp { include: String::from(header), is_standard_include: true, ..Default::default() }, at);
        }
    }
}

impl Pass for MemRefToEmitC {
    fn name(&self) -> &str {
        "convert-memref-to-emitc"
    }

    /// 全局变量与 `emitc.include` 在模块里
    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.lowering.run(self.name(), cx, ssa, op, exec)?;
        Self::add_includes(cx, ssa, op, self.lower_to_cpp);
        Ok(())
    }
}

/// 登记上游 `populateMemRefToEmitCConversionPatterns` 的全部规则
pub(super) fn add_rules(t: &mut RuleTable, types: EmitcTypes) {
    t.add(AllocaRule(types))
        .add(AllocRule(types))
        .add(CopyRule(types))
        .add(DeallocRule(types))
        .add(GlobalRule(types))
        .add(GetGlobalRule(types))
        .add(LoadRule(types))
        .add(StoreRule(types));
}

/// 静态形状、恒等布局、没有长度为 0 的维时的各维长度（上游 `isMemRefTypeLegalForEmitC`）
fn legal_shape(t: Ty) -> Option<Vec<i64>> {
    let s = t.shaped()?;
    let dims: Vec<i64> = s.shape.as_ref()?.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect::<Option<_>>()?;
    (s.extras.is_empty() && !dims.contains(&0)).then_some(dims)
}

fn elem_of(t: Ty) -> Option<Ty> {
    Some(t.shaped()?.elem.as_ref().clone().into_static())
}

fn alignment(a: &Option<Attr>) -> Option<i64> {
    match a {
        Some(a @ AttrData::Int { .. }) => a.as_i64(),
        _ => None,
    }
}

fn value(rw: &Rewriter<'_, '_>, o: OpId) -> ValueId {
    rw.ssa().op(o).result(0)
}

fn ptr(t: Ty) -> Ty {
    emitc_type("ptr", Some(format!("<{t}>")))
}

fn lvalue(t: Ty) -> Ty {
    emitc_type("lvalue", Some(format!("<{t}>")))
}

fn void_ptr() -> Ty {
    ptr(&emitc_type("opaque", Some(String::from("<\"void\">"))))
}

fn is(t: Ty, name: &str) -> bool {
    t.extended().is_some_and(|e| e.name.strip_prefix("emitc.") == Some(name))
}

fn index_attr(n: i64) -> Attr {
    Attribute::of_int(n as i128, Ty::INDEX)
}

fn constant(rw: &mut Rewriter<'_, '_>, attr: Attr, result: Ty, before: OpId) -> ValueId {
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&result);
    let c = rw.create(&emitc::ConstantOp { value: attr, result: result_ty, ..Default::default() }, before);
    value(rw, c)
}

/// `#emitc.opaque<"">`：不初始化
fn no_init() -> Attr {
    AttrData::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::from("emitc.opaque"), body: Some(Str::from("<\"\">")), params: Vec::new() }), ty: None }
}

/// 操作数换成转换后的类型
fn operand(rw: &mut Rewriter<'_, '_>, types: EmitcTypes, v: ValueId, before: OpId) -> Option<ValueId> {
    let t = types.convert(rw.ssa().value(v).ty())?;
    Some(Cast::to(rw, v, &t, before))
}

/// 上游 `getMemRefPointer`：本身是指针，或是从指针转来的
fn memref_pointer(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<ValueId> {
    if is(rw.ssa().value(v).ty(), "ptr") {
        return Some(v);
    }
    let c = rw.ssa().value(v).defining::<UnrealizedConversionCast>()?;
    match c.inputs[..] {
        [i] if is(rw.ssa().value(i).ty(), "ptr") => Some(i),
        _ => None,
    }
}

/// 上游 `calculateMemrefTotalSizeBytes`：`sizeof(元素) * 元素个数`
fn total_size(rw: &mut Rewriter<'_, '_>, dims: &[i64], elem: Ty, before: OpId) -> ValueId {
    let result_ty: Vec<Ty> = (&vec![size_t()]).iter().map(|t| rw.ssa().cfg().interners().legacy_ty(t)).collect();
    let size = rw.create(&emitc::CallOpaqueOp { callee: String::from("sizeof"), args: Some(AttrData::Array(vec![AttrData::Type(elem.clone())])), result: result_ty, ..Default::default() }, before);
    let size = value(rw, size);
    let n = constant(rw, index_attr(dims.iter().product()), Ty::INDEX, before);
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&size_t());
    let m = rw.create(&emitc::MulOp { lhs: size, rhs: n, result: result_ty, ..Default::default() }, before);
    value(rw, m)
}

/// 上游 `createPointerFromEmitcArray`：`&a[0][0]..`
fn array_pointer(rw: &mut Rewriter<'_, '_>, a: ValueId, rank: usize, elem: Ty, before: OpId) -> ValueId {
    let zero = constant(rw, index_attr(0), Ty::INDEX, before);
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&lvalue(elem));
    let s = rw.create(&emitc::SubscriptOp { value: a, indices: vec![zero; rank], result: result_ty, ..Default::default() }, before);
    let s = value(rw, s);
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&ptr(elem));
    let p = rw.create(&emitc::AddressOfOp { reference: s, result: result_ty, ..Default::default() }, before);
    value(rw, p)
}

/// 上游 `computeRowMajorLinearIndex`
fn linear_index(rw: &mut Rewriter<'_, '_>, dims: &[i64], indices: &[ValueId], before: OpId) -> ValueId {
    let Some((&first, rest)) = indices.split_first() else {
        return constant(rw, index_attr(0), Ty::INDEX, before);
    };
    let ty = rw.ty_of(first);
    let mut lin = first;
    for (&d, &i) in dims.iter().skip(1).zip(rest) {
        let size = constant(rw, index_attr(d), ty.clone(), before);
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&ty);
        let m = rw.create(&emitc::MulOp { lhs: lin, rhs: size, result: result_ty, ..Default::default() }, before);
        let m = value(rw, m);
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&ty);
        let a = rw.create(&emitc::AddOp { lhs: m, rhs: i, result: result_ty, ..Default::default() }, before);
        lin = value(rw, a);
    }
    lin
}

/// `load` / `store` 的左值：数组直接按下标取；指针按行主序线性下标取
fn element(rw: &mut Rewriter<'_, '_>, types: EmitcTypes, mem: ValueId, indices: &[ValueId], elem: Ty, op: OpId) -> Option<ValueId> {
    let mem_ty = rw.ty_of(mem);
    let dims = legal_shape(&mem_ty);
    let m = operand(rw, types, mem, op)?;
    let idx: Vec<ValueId> = indices.iter().map(|&i| operand(rw, types, i, op)).collect::<Option<_>>()?;
    let p = memref_pointer(rw, m);
    let s = match p {
        None if is(rw.ty_of(m), "array") => rw.create(&emitc::SubscriptOp { value: m, indices: idx, result: rw.ssa().cfg().interners().legacy_ty(&lvalue(elem)), ..Default::default() }, op),
        None => return None,
        Some(p) => {
            let lin = linear_index(rw, &dims?, &idx, op);
            rw.create(&emitc::SubscriptOp { value: p, indices: vec![lin], result: rw.ssa().cfg().interners().legacy_ty(&lvalue(elem)), ..Default::default() }, op)
        }
    };
    Some(value(rw, s))
}

/// `memref.alloca` → 局部变量（秩 0 的再取地址）
struct AllocaRule(EmitcTypes);

impl<'a> Rule<'a> for AllocaRule {
    type Root = memref::AllocaOp;

    fn rewrite(&self, r: &memref::AllocaOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !rw.ssa().cfg().interners().legacy_type(r.memref).shaped().is_some_and(|s| s.shape.as_ref().is_some_and(|d| d.iter().all(|d| matches!(d, Dim::Static(_))))) {
            return false;
        }
        if alignment(&r.alignment).unwrap_or(1) > 1 {
            return false;
        }
        let Some(ty) = self.0.convert(rw.ssa().cfg().interners().legacy_type(r.memref)) else { return false };
        if rw.ssa().cfg().interners().legacy_type(r.memref).shaped().is_some_and(|s| s.shape.as_ref().is_some_and(Vec::is_empty)) {
            let Some(elem) = elem_of(rw.ssa().cfg().interners().legacy_type(r.memref)).and_then(|e| self.0.convert(&e)) else { return false };
            let result_ty = rw.ssa().cfg().interners().legacy_ty(&lvalue(&elem));
            let var = rw.create(&emitc::VariableOp { value: no_init(), result: result_ty, ..Default::default() }, op);
            let var = value(rw, var);
            return Cast::replace_with(rw, op, &emitc::AddressOfOp { reference: var, result: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() });
        }
        Cast::replace_with(rw, op, &emitc::VariableOp { value: no_init(), result: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() })
    }
}

/// `memref.alloc` → `malloc` / `aligned_alloc` 再转成元素指针
struct AllocRule(EmitcTypes);

impl<'a> Rule<'a> for AllocRule {
    type Root = memref::AllocOp;

    fn rewrite(&self, r: &memref::AllocOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(dims) = legal_shape(rw.ssa().cfg().interners().legacy_type(r.memref)) else { return false };
        let Some(elem) = elem_of(rw.ssa().cfg().interners().legacy_type(r.memref)).and_then(|e| self.0.convert(&e)) else { return false };
        let Some(ty) = self.0.convert(rw.ssa().cfg().interners().legacy_type(r.memref)) else { return false };
        let total = total_size(rw, &dims, &elem, op);
        let (callee, args) = match alignment(&r.alignment) {
            Some(a) => {
                let a = constant(rw, index_attr(a), size_t(), op);
                ("aligned_alloc", vec![a, total])
            }
            None => ("malloc", vec![total]),
        };
        let result_ty: Vec<Ty> = (&vec![void_ptr()]).iter().map(|t| rw.ssa().cfg().interners().legacy_ty(t)).collect();
        let call = rw.create(&emitc::CallOpaqueOp { callee: String::from(callee), arg_operands: args, result: result_ty, ..Default::default() }, op);
        let call = value(rw, call);
        let dest_ty = rw.ssa().cfg().interners().legacy_ty(&ptr(&elem));
        let c = rw.create(&emitc::CastOp { source: call, dest: dest_ty, ..Default::default() }, op);
        let mut v = value(rw, c);
        if ty != ptr(&elem) {
            let h_outputs = alloc::vec![rw.ssa().cfg().interners().legacy_ty(&ty)];
            let u = rw.create(&UnrealizedConversionCast { inputs: vec![v], outputs: h_outputs, ..Default::default() }, op);
            v = value(rw, u);
        }
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// `memref.dealloc` → `free`（只转由指针来的 memref）
struct DeallocRule(EmitcTypes);

impl<'a> Rule<'a> for DeallocRule {
    type Root = memref::DeallocOp;

    fn rewrite(&self, r: &memref::DeallocOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(m) = operand(rw, self.0, r.memref, op) else { return false };
        let Some(p) = memref_pointer(rw, m) else { return false };
        let dest_ty = rw.ssa().cfg().interners().legacy_ty(&void_ptr());
        let c = rw.create(&emitc::CastOp { source: p, dest: dest_ty, ..Default::default() }, op);
        let c = value(rw, c);
        rw.create(&emitc::CallOpaqueOp { callee: String::from("free"), arg_operands: vec![c], ..Default::default() }, op);
        rw.erase(op);
        true
    }
}

/// `memref.copy` → `memcpy`；秩 0 的读出再写入
struct CopyRule(EmitcTypes);

impl<'a> Rule<'a> for CopyRule {
    type Root = memref::CopyOp;

    fn rewrite(&self, r: &memref::CopyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (src_ty, dst_ty) = (rw.ty_of(r.source), rw.ty_of(r.target));
        let (Some(dims), Some(_)) = (legal_shape(&src_ty), legal_shape(&dst_ty)) else { return false };
        let Some(elem) = elem_of(&src_ty).and_then(|e| self.0.convert(&e)) else { return false };
        let (Some(src), Some(dst)) = (operand(rw, self.0, r.source, op), operand(rw, self.0, r.target, op)) else { return false };
        if dims.is_empty() {
            let (Some(sp), Some(dp)) = (memref_pointer(rw, src), memref_pointer(rw, dst)) else { return false };
            let zero = constant(rw, index_attr(0), Ty::INDEX, op);
            let result_ty = rw.ssa().cfg().interners().legacy_ty(&lvalue(&elem));
            let s = rw.create(&emitc::SubscriptOp { value: sp, indices: vec![zero], result: result_ty, ..Default::default() }, op);
            let s = value(rw, s);
            let result_ty = rw.ssa().cfg().interners().legacy_ty(&elem);
            let v = rw.create(&emitc::LoadOp { operand: s, result: result_ty, ..Default::default() }, op);
            let v = value(rw, v);
            let result_ty = rw.ssa().cfg().interners().legacy_ty(&lvalue(&elem));
            let d = rw.create(&emitc::SubscriptOp { value: dp, indices: vec![zero], result: result_ty, ..Default::default() }, op);
            let d = value(rw, d);
            rw.create(&emitc::AssignOp { var: d, value: v, ..Default::default() }, op);
            rw.erase(op);
            return true;
        }
        if !is(rw.ty_of(src), "array") || !is(rw.ty_of(dst), "array") {
            return false;
        }
        let sp = array_pointer(rw, src, dims.len(), &elem, op);
        let dp = array_pointer(rw, dst, dims.len(), &elem, op);
        let total = total_size(rw, &dims, &elem, op);
        rw.create(&emitc::CallOpaqueOp { callee: String::from("memcpy"), arg_operands: vec![dp, sp, total], ..Default::default() }, op);
        rw.erase(op);
        true
    }
}

/// `memref.global` → `emitc.global`（私有的 `static`，公开的 `extern`；秩 0 的取元素类型与 splat 值）
struct GlobalRule(EmitcTypes);

impl<'a> Rule<'a> for GlobalRule {
    type Root = memref::GlobalOp;

    fn rewrite(&self, r: &memref::GlobalOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(s) = r.type_.shaped() else { return false };
        let Some(shape) = s.shape.as_ref() else { return false };
        if shape.iter().any(|d| !matches!(d, Dim::Static(_))) || alignment(&r.alignment).unwrap_or(1) > 1 {
            return false;
        }
        let Some(mut ty) = self.0.convert(&r.type_) else { return false };
        let private = match r.sym_visibility.as_deref() {
            None | Some("public") => false,
            Some("private") => true,
            _ => return false,
        };
        let mut init = r.initial_value.clone().filter(|a| *a != AttrData::Unit);
        if shape.is_empty() {
            let Some(elem) = self.0.convert(&s.elem) else { return false };
            ty = elem;
            init = init.map(|a| splat(a, &r.type_));
        }
        let g = emitc::GlobalOp { sym_name: r.sym_name.clone(), type_: ty, initial_value: init, extern_specifier: !private, static_specifier: private, const_specifier: r.constant, ..Default::default() };
        rw.create(&g, op);
        rw.erase(op);
        true
    }
}

/// 元素属性 `a`（类型取 memref `t` 对应的张量）是 splat 时取出那个元素
fn splat(a: Attr, t: Ty) -> Attr {
    let typed = match &a {
        AttrData::Builtin { name, body, ty: None } => {
            let Some(s) = t.shaped() else { return a };
            let mut tensor = s.clone();
            tensor.kind = mlircontext::ShapedKind::Tensor;
            tensor.extras.clear();
            AttrData::Builtin { name: name.clone(), body: body.clone(), ty: Some(TypeData::Shaped(alloc::boxed::Box::new(tensor.into_static()))) }
        }
        _ => a.clone(),
    };
    let Ok(c) = Const::try_from(&typed) else { return a };
    let Some(v) = c.splat_value() else { return a };
    v.into_attr(t.shaped().map_or(Ty::NONE, |s| s.elem.as_ref().clone())).into_static()
}

/// `memref.get_global` → `emitc.get_global`（秩 0 的再取地址）
struct GetGlobalRule(EmitcTypes);

impl<'a> Rule<'a> for GetGlobalRule {
    type Root = memref::GetGlobalOp;

    fn rewrite(&self, r: &memref::GetGlobalOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ty) = self.0.convert(rw.ssa().cfg().interners().legacy_type(r.result)) else { return false };
        if rw.ssa().cfg().interners().legacy_type(r.result).shaped().is_some_and(|s| s.shape.as_ref().is_some_and(Vec::is_empty)) {
            let Some(elem) = elem_of(rw.ssa().cfg().interners().legacy_type(r.result)).and_then(|e| self.0.convert(&e)) else { return false };
            let result_ty = rw.ssa().cfg().interners().legacy_ty(&lvalue(&elem));
            let g = rw.create(&emitc::GetGlobalOp { name: r.name.clone(), result: result_ty, ..Default::default() }, op);
            let g = value(rw, g);
            return Cast::replace_with(rw, op, &emitc::AddressOfOp { reference: g, result: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() });
        }
        Cast::replace_with(rw, op, &emitc::GetGlobalOp { name: r.name.clone(), result: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() })
    }
}

/// `memref.load` → `emitc.subscript` + `emitc.load`
struct LoadRule(EmitcTypes);

impl<'a> Rule<'a> for LoadRule {
    type Root = memref::LoadOp;

    fn rewrite(&self, r: &memref::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ty) = self.0.convert(rw.ssa().cfg().interners().legacy_type(r.result)) else { return false };
        let Some(s) = element(rw, self.0, r.memref, &r.indices, &ty, op) else { return false };
        Cast::replace_with(rw, op, &emitc::LoadOp { operand: s, result: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() })
    }
}

/// `memref.store` → `emitc.subscript` + `emitc.assign`
struct StoreRule(EmitcTypes);

impl<'a> Rule<'a> for StoreRule {
    type Root = memref::StoreOp;

    fn rewrite(&self, r: &memref::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mem_ty = rw.ty_of(r.memref);
        let Some(elem) = elem_of(&mem_ty).and_then(|e| self.0.convert(&e)) else { return false };
        let Some(s) = element(rw, self.0, r.memref, &r.indices, &elem, op) else { return false };
        let Some(v) = operand(rw, self.0, r.value, op) else { return false };
        rw.create(&emitc::AssignOp { var: s, value: v, ..Default::default() }, op);
        rw.erase(op);
        true
    }
}
