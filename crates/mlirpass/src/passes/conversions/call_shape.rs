//! aarch64 与 x86-64 选指令共用的调用边界：参数、返回值、调用结果按寄存器类（[`Class`]）拆成各部分。不是 pass。
//! 哪一部分放哪个寄存器、怎么拷，由各目标的 `ctrl.rs` 按自己的调用约定做。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{At, Attr, AttrData, BlockId, Context, OpId, StaticSingleAssignment, Ty, ValueId};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::llvm;
use mlirformat::{AbiClass, Const, Printer};

use super::llvm_lower::{leaf_value, leaves, var_fixed};
use super::reg_class::{Class, is_wide};
use super::{Cast, retype_arg};
use crate::behaviors::ISel;
use crate::behaviors::LlvmTy;
use crate::{PassError, PassRewriter, RuleRewriter};

/// 各值的各部分换成调用约定的分类
pub(super) fn abi_classes(vals: &[Vec<Class>]) -> Vec<Vec<AbiClass>> {
    vals.iter().map(|cs| cs.iter().map(|&c| c.abi()).collect()).collect()
}

/// 各实参的各部分（[`Class::parts`]）；有放不进寄存器的为 `None`
pub(super) fn arg_classes(ctx: &Context, ssa: &StaticSingleAssignment<'_>, args: &[ValueId]) -> Option<Vec<Vec<Class>>> {
    let mut classes = Vec::with_capacity(args.len());
    for &v in args {
        classes.push(Class::parts(ctx, ssa.value(v).ty())?);
    }
    Some(classes)
}

/// 同 [`arg_classes`]，函数入口块的参数：放不进寄存器时报错
pub(super) fn param_classes(pass: &str, ctx: &Context, ssa: &StaticSingleAssignment<'_>, args: &[ValueId]) -> Result<Vec<Vec<Class>>, PassError> {
    let mut classes = Vec::with_capacity(args.len());
    for &a in args {
        let ty = ssa.value(a).ty();
        match Class::parts(ctx, ty) {
            Some(cs) => classes.push(cs),
            None => return Err(PassError::new(pass, alloc::format!("参数类型 `{ty}` 放不进寄存器", ty = Printer::type_text(ctx, ty)))),
        }
    }
    Ok(classes)
}

/// 入口块以外各块的参数换成虚拟寄存器类型（`virt`：类的虚拟寄存器），还没转换的使用者经类型转换拿回 llvm 类型
pub(super) fn retype_block_args(pass: &str, ctx: &Context, rw: &mut PassRewriter<'_, '_>, blocks: &[BlockId], virt: impl Fn(&Context, Class) -> Ty) -> Result<(), PassError> {
    for &blk in blocks {
        for a in rw.ssa().block(blk).args().to_vec() {
            let ty = rw.ty_of(a);
            if let Some(c) = Class::of(ctx, ty) {
                retype_arg(rw, a, virt(ctx, c));
                continue;
            }
            if !is_wide(ctx, ty) {
                return Err(PassError::new(pass, alloc::format!("块参数的类型 `{ty}` 放不进寄存器", ty = Printer::type_text(ctx, ty))));
            }
            // `i128`：低半用原参数，高半添在后面，拼回给还没转换的使用者
            let g = virt(ctx, Class::X(64));
            rw.set_type(a, g);
            let hi = rw.add_arg(blk, g);
            let back = rw.new_value(&UnrealizedConversionCast { inputs: alloc::vec![a, hi], outputs: alloc::vec![ty], ..Default::default() }, At::Start(blk));
            let cast = rw.ssa().value(back).defining_op().expect("刚建的转换");
            rw.replace_uses_if(a, back, |u| u.op != cast);
        }
    }
    Ok(())
}

/// 聚合的一个叶子：（位置，占的寄存器）
type LeafParts = (Vec<i64>, Vec<Class>);

/// 聚合类型的各叶子：（位置，占的寄存器）；有放不进寄存器的叶子时为 `None`
fn leaf_parts(ctx: &Context, t: Ty) -> Option<Vec<LeafParts>> {
    let class = |t: LlvmTy| match t {
        LlvmTy::Int(w) if w <= 64 => Some(alloc::vec![Class::X(w)]),
        LlvmTy::Int(128) => Some(alloc::vec![Class::X(64), Class::X(64)]),
        LlvmTy::Ptr => Some(alloc::vec![Class::X(64)]),
        LlvmTy::F32 => Some(alloc::vec![Class::F32]),
        LlvmTy::F64 => Some(alloc::vec![Class::F64]),
        _ => None,
    };
    leaves(&LlvmTy::of(ctx, t)?).into_iter().map(|(at, t, _)| Some((at, class(t)?))).collect()
}

/// 返回值 `v` 的各部分：（类，值）。聚合按叶子拆，没填过的叶子（undef）值为 `None`；聚合不是 `insertvalue` 拼出来的为 `None`。
/// `parts`：一个标量 / `i128` 占的各个寄存器里的值（目标发射器的 `parts`）
pub(super) fn ret_parts<'s, 'a, E: ISel<'s, 'a>>(ctx: &Context, e: &mut E, v: ValueId, parts: impl Fn(&mut E, &Context, ValueId) -> Option<Vec<ValueId>>) -> Option<Vec<(Class, Option<ValueId>)>> {
    let ty = e.ir().value(v).ty();
    let fields = match Class::parts(ctx, ty) {
        Some(cs) => alloc::vec![(cs, Some(v))],
        None => leaf_parts(ctx, ty)?.into_iter().map(|(at, cs)| Some((cs, leaf_value(e.ir(), v, &at)?))).collect::<Option<Vec<_>>>()?,
    };
    let mut out = Vec::with_capacity(fields.len());
    for (cs, x) in fields {
        match x {
            Some(x) => {
                let xs = parts(e, ctx, x)?;
                if xs.len() != cs.len() {
                    return None;
                }
                out.extend(cs.into_iter().zip(xs.into_iter().map(Some)));
            }
            None => out.extend(cs.into_iter().map(|c| (c, None))),
        }
    }
    Some(out)
}

/// 一次调用的样子（`llvm.call` / `llvm.invoke` 共用）
pub(super) struct CallShape {
    /// 符号名，或函数指针的值
    pub(super) target: Result<String, ValueId>,
    pub(super) args: Vec<ValueId>,
    /// 变参调用的固定参数个数
    pub(super) fixed: Option<usize>,
    /// 结果的各叶子（标量是一个，位置为空）
    leaves: Vec<LeafParts>,
    /// 结果是聚合（只被取叶子的 `extractvalue` 用）
    is_agg: bool,
}

impl CallShape {
    /// 结果：一个标量 / `i128`，或这些组成的聚合（只被取叶子的 `extractvalue` 用）；变参调用的固定参数个数取自 `var_callee_type`
    pub(super) fn of(rw: &RuleRewriter<'_, '_>, op: OpId, result: &[Ty], callee: &Option<Attr>, callee_operands: &[ValueId], var_callee_type: &Option<Attr>) -> Option<Self> {
        let ctx = rw.ctx();
        if result.len() > 1 {
            return None;
        }
        let fixed = match var_callee_type.map(|x| ctx.attr_data(x)) {
            None => None,
            Some(AttrData::Type(t)) => Some(var_fixed(ctx, *t)?),
            Some(_) => return None,
        };
        let leaves: Vec<LeafParts> = match result.first() {
            None => Vec::new(),
            Some(t) => match Class::parts(ctx, *t) {
                Some(cs) => alloc::vec![(Vec::new(), cs)],
                None => leaf_parts(ctx, *t)?,
            },
        };
        let is_agg = result.first().is_some_and(|t| Class::parts(ctx, *t).is_none());
        if is_agg {
            let res = rw.ssa().op(op).results()[0];
            let leaf = |u: OpId| rw.ssa().op(u).get::<llvm::ExtractValueOp>().and_then(|x| Const::ints_of(ctx, x.position)).is_some_and(|p| leaves.iter().any(|(at, _)| *at == p));
            if !rw.ssa().value(res).uses().iter().all(|u| leaf(u.op)) {
                return None;
            }
        }
        let (target, args) = match callee.map(|x| ctx.attr_data(x)) {
            Some(AttrData::SymbolRef(path)) => (Ok(String::from(ctx.sym_str(*path.last()?))), callee_operands.to_vec()),
            Some(_) => return None,
            None => {
                let (&f, rest) = callee_operands.split_first()?;
                (Err(f), rest.to_vec())
            }
        };
        Some(Self { target, args, fixed, leaves, is_agg })
    }

    /// 结果寄存器的类
    pub(super) fn rets(&self) -> Vec<Class> {
        self.leaves.iter().flat_map(|(_, cs)| cs).copied().collect()
    }

    /// 用拷回虚拟寄存器的结果 `vals` 替换 `op` 的结果（聚合时替换各 `extractvalue`），删掉 `op`
    pub(super) fn replace(&self, rw: &mut RuleRewriter<'_, '_>, op: OpId, vals: &[ValueId]) {
        let ctx = rw.ctx();
        let mut parts = Vec::with_capacity(self.leaves.len());
        let mut pos = 0;
        for (_, g) in &self.leaves {
            parts.push(vals[pos..pos + g.len()].to_vec());
            pos += g.len();
        }
        let put = |rw: &mut RuleRewriter<'_, '_>, o: OpId, p: &[ValueId]| {
            if p.len() == 1 {
                Cast::replace(rw, o, p);
            } else {
                Cast::replace_many(rw, o, p);
            }
        };
        if vals.is_empty() {
            rw.erase(op);
        } else if !self.is_agg {
            put(rw, op, &parts[0]);
        } else {
            // 每个 `extractvalue` 换成它取的叶子
            let res = rw.ssa().op(op).results()[0];
            let users: Vec<OpId> = rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
            for u in users {
                let Some(x) = rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
                let Some(p) = Const::ints_of(ctx, x.position).and_then(|p| self.leaves.iter().position(|(at, _)| *at == p)) else { continue };
                put(rw, u, &parts[p]);
            }
            rw.erase(op);
        }
    }
}

/// 落地块 `lp`（`llvm.landingpad`）的结果换成 `parts`（虚拟寄存器里的异常指针、选择子）：`extractvalue` 换成对应字段，
/// 其余使用者（`resume` 等）经转换取回两个字段
pub(super) fn replace_pad(rw: &mut RuleRewriter<'_, '_>, lp: OpId, parts: [ValueId; 2]) {
    let ctx = rw.ctx();
    let res = rw.ssa().op(lp).results()[0];
    let users: Vec<OpId> = rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
    for u in users {
        let Some(x) = rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
        let Some(i) = Const::ints_of(ctx, x.position).and_then(|p| p.first().copied()) else { continue };
        let Some(&p) = parts.get(i as usize) else { continue };
        Cast::replace(rw, u, &[p]);
    }
    Cast::replace_many(rw, lp, &parts);
}

/// 结构体 `v` 的第 0 个字段（转换后的值）
pub(super) fn field0<'s, 'a, E: ISel<'s, 'a>>(e: &mut E, v: ValueId) -> Option<ValueId> {
    match crate::behaviors::field0_source(e.ir(), v)? {
        Ok(p) => Some(p),
        Err(x) => e.get(x),
    }
}
