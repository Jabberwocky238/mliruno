//! `FuncToEmitC`：`func.func` / `func.call` / `func.return` → `emitc.func` / `emitc.call` / `emitc.return`（MLIR 的
//! `-convert-func-to-emitc`，`FuncToEmitC.cpp`）。
//!
//! 类型按 [`EmitcTypes`] 转（memref → `!emitc.array`）；返回数组的函数不转。声明加 `extern`、私有定义加 `static`。
//! 多个结果：`lower-to-cpp`（缺省真）时不转；否则结果打包进按类型命名的 `emitc.class struct @return_<类型..>`（模块里
//! 没有就建，字段 `field0`、`field1`..），`return` 用 `emitc.variable` + `emitc.member` + `emitc.assign` 填好再
//! `emitc.load`，调用处用 `emitc.member` 取出用到的字段。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attribute, Extended, FunctionType, NamedAttr, OpId, Str, Ty, Type, ValueId};
use mlirformat::dialects::{builtin::UnrealizedConversionCast, emitc, func};
use mlirformat::{At, SsaCfg};

use super::Build;
use super::emitc_lower::{EmitcTypes, emitc_type};
use crate::{Pass, PassCx, PassError};

/// func → emitc
pub struct FuncToEmitC {
    lower_to_cpp: bool,
    types: EmitcTypes,
}

impl Default for FuncToEmitC {
    fn default() -> Self {
        Self { lower_to_cpp: true, types: EmitcTypes::default() }
    }
}

impl FuncToEmitC {
    pub fn new() -> Self {
        Self::default()
    }

    /// 选项 `lower-to-cpp`：为真时多结果的函数不转
    pub fn lower_to_cpp(self, on: bool) -> Self {
        Self { lower_to_cpp: on, ..self }
    }

    /// 类型转换（`convert-to-emitc` 一起转 arith 时带 `index` → `!emitc.size_t`）
    pub(super) fn types(self, types: EmitcTypes) -> Self {
        Self { types, ..self }
    }
}

impl Pass for FuncToEmitC {
    fn name(&self) -> &str {
        "convert-func-to-emitc"
    }

    /// 多结果的打包结构体建在模块里
    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let old_casts: mlircontext::IdSet<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<UnrealizedConversionCast>()).collect();
        let mut b = Build::new(ssa, cx.dialects());
        let funcs: Vec<OpId> = b.ssa.op(op).preorder().filter(|&o| b.ssa.op(o).is::<func::FuncOp>()).collect();
        for f in funcs {
            self.func(&mut b, op, f);
        }
        let rest: Vec<OpId> = b.ssa.op(op).preorder().filter(|&o| b.ssa.op(o).is::<func::Return>() || b.ssa.op(o).is::<func::Call>()).collect();
        for o in rest {
            if b.ssa.op(o).is::<func::Return>() {
                self.ret(&mut b, op, o);
            } else {
                self.call(&mut b, op, o);
            }
        }
        // 本 pass 建的、最后没人用的转换删掉
        loop {
            let dead: Vec<OpId> = b.ssa.op(op).preorder().filter(|&o| b.ssa.op(o).is::<UnrealizedConversionCast>() && !old_casts.contains(&o) && b.ssa.op(o).results().iter().all(|&r| !b.ssa.value(r).has_uses())).collect();
            if dead.is_empty() {
                break;
            }
            for o in dead {
                b.ssa.op_mut(o).erase();
            }
        }
        Ok(())
    }
}

impl FuncToEmitC {
    fn func(&self, b: &mut Build<'_, '_>, module: OpId, op: OpId) {
        let Some(f) = b.ssa.op(op).get::<func::FuncOp>() else { return };
        let Some(sig) = f.function_type.function() else { return };
        if sig.results.len() > 1 && self.lower_to_cpp {
            return;
        }
        let Some(inputs) = sig.inputs.iter().map(|t| self.types.convert(t)).collect::<Option<Vec<_>>>() else { return };
        let Some(results) = sig.results.iter().map(|t| self.types.convert(t)).collect::<Option<Vec<_>>>() else { return };
        if results.iter().any(is_array) {
            return;
        }
        let result = match results.len() {
            0 => None,
            1 => Some(results[0].clone()),
            _ => match multi_return_type(b, module, op, &results) {
                Some(t) => Some(t),
                None => return,
            },
        };
        let declaration = b.ssa.region(f.body).blocks().is_empty();
        let private = f.sym_visibility.as_deref() == Some("private");
        let specifier = if declaration {
            Some("extern")
        } else if private {
            Some("static")
        } else {
            None
        };
        let mut attrs = f.attrs.clone();
        if f.no_inline {
            attrs.push(NamedAttr { name: Str::from("no_inline"), value: None });
        }
        let n = b.op(
            &emitc::FuncOp {
                sym_name: f.sym_name.clone(),
                function_type: Type::Function(Box::new(FunctionType { inputs: inputs.clone(), results: result.into_iter().collect() })),
                specifiers: specifier.map(|s| Attribute::Array(vec![Attribute::Str { lit: Str::from(s), ty: None }])),
                arg_attrs: f.arg_attrs.clone(),
                res_attrs: f.res_attrs.clone(),
                sym_visibility: f.sym_visibility.clone(),
                attrs,
                ..Default::default()
            },
            At::Before(op),
        );
        let r = b.ssa.op(n).region(0);
        b.ssa.region_mut(f.body).splice(r, 0);
        if let Some(&entry) = b.ssa.region(r).blocks().first() {
            let args = b.ssa.block(entry).args().to_vec();
            for (a, t) in args.into_iter().zip(inputs) {
                b.retype_arg(a, t);
            }
        }
        b.ssa.op_mut(op).erase();
    }

    fn ret(&self, b: &mut Build<'_, '_>, module: OpId, op: OpId) {
        let Some(r) = b.ssa.op(op).get::<func::Return>() else { return };
        if r.operands.len() > 1 && self.lower_to_cpp {
            return;
        }
        let Some(tys) = r.operands.iter().map(|&v| self.types.convert(b.ssa.value(v).ty())).collect::<Option<Vec<_>>>() else { return };
        if tys.iter().any(is_array) {
            return;
        }
        let at = At::Before(op);
        let vals: Vec<ValueId> = r.operands.iter().zip(&tys).map(|(&v, t)| b.cast_to(v, t, at)).collect();
        let operand = match vals.len() {
            0 => None,
            1 => Some(vals[0]),
            _ => {
                let Some(st) = multi_return_type(b, module, op, &tys) else { return };
                let result_ty = b.ssa.interners().legacy_ty(&lvalue(&st));
                let var = b.value(&emitc::VariableOp { value: opaque_attr(""), result: result_ty, ..Default::default() }, at);
                for (i, (v, t)) in vals.iter().zip(&tys).enumerate() {
                    let result_ty = b.ssa.interners().legacy_ty(&lvalue(t));
                    let m = b.value(&emitc::MemberOp { member: format!("field{i}"), operand: var, result: result_ty, ..Default::default() }, at);
                    b.op(&emitc::AssignOp { var: m, value: *v, ..Default::default() }, at);
                }
                Some(b.value(&emitc::LoadOp { operand: var, result: b.ssa.interners().legacy_ty(&st), ..Default::default() }, at))
            }
        };
        b.op(&emitc::ReturnOp { operand, ..Default::default() }, at);
        b.ssa.op_mut(op).erase();
    }

    fn call(&self, b: &mut Build<'_, '_>, module: OpId, op: OpId) {
        let Some(c) = b.ssa.op(op).get::<func::Call>() else { return };
        if c.results.len() > 1 && self.lower_to_cpp {
            return;
        }
        let Some(results) = c.results.iter().map(|t| self.types.convert(b.ssa.interners().legacy_type(*t))).collect::<Option<Vec<_>>>() else { return };
        if results.iter().any(is_array) {
            return;
        }
        let at = At::Before(op);
        let mut operands = Vec::with_capacity(c.operands.len());
        for &v in &c.operands {
            let Some(t) = self.types.convert(b.ssa.value(v).ty()) else { return };
            operands.push(b.cast_to(v, &t, at));
        }
        let mut attrs = c.attrs.clone();
        if c.no_inline {
            attrs.push(NamedAttr { name: Str::from("no_inline"), value: None });
        }
        let olds: Vec<ValueId> = b.ssa.op(op).results().to_vec();
        let news: Vec<Option<ValueId>> = if results.len() <= 1 {
            let result_ty: Vec<Ty> = (&results).iter().map(|t| b.ssa.interners().legacy_ty(t)).collect();
            let n = b.op(&emitc::CallOp { callee: c.callee.clone(), operands, arg_attrs: c.arg_attrs.clone(), res_attrs: c.res_attrs.clone(), result: result_ty, attrs, ..Default::default() }, at);
            b.ssa.op(n).results().iter().map(|&v| Some(v)).collect()
        } else {
            let Some(st) = multi_return_type(b, module, op, &results) else { return };
            let result_ty: Vec<Ty> = (&vec![st]).iter().map(|t| b.ssa.interners().legacy_ty(t)).collect();
            let s = b.value(&emitc::CallOp { callee: c.callee.clone(), operands, result: result_ty, ..Default::default() }, at);
            let mut out = Vec::with_capacity(olds.len());
            for (i, (&o, t)) in olds.iter().zip(&results).enumerate() {
                out.push(b.ssa.value(o).has_uses().then(|| b.value(&emitc::MemberOp { member: format!("field{i}"), operand: s, result: b.ssa.interners().legacy_ty(&t), ..Default::default() }, at)));
            }
            out
        };
        for (o, n) in olds.into_iter().zip(news) {
            let Some(n) = n else { continue };
            let old_ty = b.ty(o);
            let h_outputs = vec![b.ssa.interners().legacy_ty(&old_ty)];
            let back = if b.ty(n) == old_ty { n } else { b.value(&UnrealizedConversionCast { inputs: vec![n], outputs: h_outputs, ..Default::default() }, at) };
            b.ssa.value_mut(o).replace_all_uses(back);
        }
        b.ssa.op_mut(op).erase();
    }
}

fn is_array(t: &Type<'_>) -> bool {
    t.extended().is_some_and(|e| &*e.name == "emitc.array")
}

/// `#emitc.opaque<"s">`
fn opaque_attr(s: &str) -> Attribute<'static> {
    Attribute::Extended { ext: Box::new(Extended { name: Str::from("emitc.opaque"), body: Some(Str::from(format!("<\"{s}\">"))), params: Vec::new() }), ty: None }
}

/// `!emitc.lvalue<t>`
fn lvalue(t: &Type<'static>) -> Type<'static> {
    emitc_type("lvalue", Some(format!("<{t}>")))
}

/// 上游 `getOrCreateMultiReturnType`：`!emitc.opaque<"struct return_<类型..>">`；模块里没有这个结构体就建在 `op`
/// 所在的模块顶层 op 之前。同名的不是字段对得上的结构体时为 `None`
fn multi_return_type(b: &mut Build<'_, '_>, module: OpId, op: OpId, types: &[Type<'static>]) -> Option<Type<'static>> {
    let mut name = String::from("return");
    for t in types {
        let s: String = format!("{t}").chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        name.push('_');
        name.push_str(&s);
    }
    let body = b.ssa.op(module).regions().first().and_then(|&r| b.ssa.region(r).blocks().first().copied())?;
    let mut top = op;
    while let Some(p) = b.ssa.op(top).parent_op() {
        if p == module {
            break;
        }
        top = p;
    }
    let existing = b.ssa.block(body).ops().find(|&o| {
        b.ssa.op(o).get::<emitc::ClassOp>().is_some_and(|c| matches!(&c.sym_name, Attribute::Str { lit, .. } if **lit == *name))
    });
    if let Some(c) = existing {
        let cls = b.ssa.op(c).get::<emitc::ClassOp>()?;
        if cls.class_type != Some(emitc::ClassType::Struct) {
            return None;
        }
        let blk = b.ssa.region(cls.body).blocks().first().copied()?;
        let fields: Vec<emitc::FieldOp> = b.ssa.block(blk).ops().filter_map(|o| b.ssa.op(o).get::<emitc::FieldOp>()).collect();
        if b.ssa.block(blk).ops().any(|o| b.ssa.op(o).is::<emitc::FuncOp>()) || fields.len() != types.len() {
            return None;
        }
        if fields.iter().zip(types).enumerate().any(|(i, (f, t))| f.sym_name != format!("field{i}") || f.type_ != *t) {
            return None;
        }
    } else {
        let c = b.op(&emitc::ClassOp { sym_name: Attribute::Str { lit: Str::from(name.clone()), ty: None }, class_type: Some(emitc::ClassType::Struct), ..Default::default() }, At::Before(top));
        let r = b.ssa.op(c).region(0);
        let blk = b.ssa.region_mut(r).add_block();
        for (i, t) in types.iter().enumerate() {
            b.op(&emitc::FieldOp { sym_name: format!("field{i}"), type_: t.clone(), ..Default::default() }, At::End(blk));
        }
    }
    Some(emitc_type("opaque", Some(format!("<\"struct {name}\">"))))
}
