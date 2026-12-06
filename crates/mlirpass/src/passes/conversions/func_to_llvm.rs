//! `FuncToLlvm`：func 方言 → llvm 方言（对应 MLIR 的 `-convert-func-to-llvm`）。类型按 [`LlvmTypes`] 转。
//!
//! - `func.func` → `llvm.func`：签名里的有秩 memref 参数展开成描述符的各项（分配指针、对齐指针、偏移、各维大小、
//!   各维步长，同 MLIR 的缺省调用约定），入口块里再拼回描述符；多个结果打包成结构体返回。
//! - `func.return` → `llvm.return`（多个值先打包）；`func.call` / `func.call_indirect` → `llvm.call`（memref 实参
//!   拆成各项，多个结果从结构体里取出）；`func.constant` → `llvm.mlir.addressof`。
//!
//! 任务拆分：每个函数的函数体（入口块参数、`return`、`call`）是一个任务，经 `exec` 并行（[`Split`]）；
//! 函数头（`func.func` 换成 `llvm.func`）改的是模块，在全部任务归还后原地做。须跑在模块上。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, NamedAttr, OpId, Str, Type, ValueId};
use mlirformat::dialects::{builtin::UnrealizedConversionCast, func, llvm};
use mlirformat::{At, Exec, SsaCfg};

use super::{Build, LlvmTypes, Split};
use crate::{Pass, PassCx, PassError};

/// func → llvm
#[derive(Debug, Default, Clone, Copy)]
pub struct FuncToLlvm {
    types: LlvmTypes,
}

impl FuncToLlvm {
    /// 按 `types` 转换类型（`index` 的位宽）
    pub fn new(types: LlvmTypes) -> Self {
        Self { types }
    }
}

impl Pass for FuncToLlvm {
    fn name(&self) -> &str {
        "convert-func-to-llvm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        if ssa.get::<func::FuncOp>(op).is_some() {
            return Err(PassError::new(self.name(), "须跑在模块上（要把 func.func 换成 llvm.func）"));
        }
        let name = self.name();
        Split::run(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId]| self.work(name, cx, ssa, root, skip))
    }
}

impl FuncToLlvm {
    /// 一个任务：`root` 内部（`skip` 的内部除外）的 return / call / constant 与函数体入口；`root` 本身是函数时
    /// 只做它的函数体（函数头留给外层），否则遇到的函数连头一起换
    fn work(&self, pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Result<(), PassError> {
        let ops = Split::ops_within(ssa, root, skip);
        let mut b = Build::new(ssa, cx.dialects());
        if let Some(f) = b.ssa.get::<func::FuncOp>(root) {
            self.entry(&mut b, &f);
        }
        for o in ops {
            if !b.ssa.contains(o) {
                continue;
            }
            let at = At::Before(o);
            if let Some(f) = b.ssa.get::<func::FuncOp>(o) {
                if !skip.contains(&o) {
                    self.entry(&mut b, &f);
                }
                self.header(&mut b, o, &f);
            } else if let Some(r) = b.ssa.get::<func::Return>(o) {
                let vals: Vec<ValueId> = r.operands.iter().map(|&v| self.arg(&mut b, v, at)).collect();
                let arg = self.pack(&mut b, &vals, at).into_iter().collect();
                b.op(&llvm::ReturnOp { arg, ..Default::default() }, at);
                b.ssa.erase(o);
            } else if let Some(c) = b.ssa.get::<func::Call>(o) {
                let callee = Some(c.callee.clone());
                self.call(&mut b, o, callee, None, &c.operands);
            } else if let Some(c) = b.ssa.get::<func::CallIndirect>(o) {
                self.call(&mut b, o, None, Some(c.callee), &c.callee_operands);
            } else if let Some(c) = b.ssa.get::<func::Constant>(o) {
                let res = self.types.ptr();
                let v = b.value(&llvm::AddressOfOp { global_name: c.value.clone(), res, ..Default::default() }, at);
                let old = b.ty(b.ssa.result(o, 0));
                let v = b.cast_to(v, &old, at);
                b.ssa.replace_op(o, &[v]);
            }
        }
        if let Some(o) = Split::ops_within(ssa, root, skip).into_iter().find(|&o| ssa.name(o).starts_with("func.")) {
            return Err(PassError::new(pass, alloc::format!("`{}` 没能转换", ssa.name(o))));
        }
        Ok(())
    }

    /// 值转成转换后的类型（插转换）
    fn arg(&self, b: &mut Build<'_, '_>, v: ValueId, at: At) -> ValueId {
        let to = self.types.convert(b.ssa.value_type(v));
        b.cast_to(v, &to, at)
    }

    /// 签名里的参数类型：有秩 memref 展开成描述符各项
    fn expanded(&self, tys: &[Type<'_>]) -> Vec<Type<'static>> {
        let mut out = Vec::with_capacity(tys.len());
        for t in tys {
            match self.types.memref_rank(t) {
                Some(rank) => out.extend(self.types.descriptor_fields(rank)),
                None => out.push(self.types.convert(t)),
            }
        }
        out
    }

    /// 多个值打包成结构体（`poison` + 逐个 `insertvalue`）；一个原样，没有为 `None`
    fn pack(&self, b: &mut Build<'_, '_>, vals: &[ValueId], at: At) -> Option<ValueId> {
        let tys: Vec<Type<'static>> = vals.iter().map(|&v| b.ty(v)).collect();
        let res = self.types.packed(&tys)?;
        if let [v] = vals {
            return Some(*v);
        }
        let mut acc = b.value(&llvm::PoisonOp { res: res.clone(), ..Default::default() }, at);
        for (i, &v) in vals.iter().enumerate() {
            acc = b.value(&llvm::InsertValueOp { container: acc, value: v, position: position(&[i as i64]), res: res.clone(), ..Default::default() }, at);
        }
        Some(acc)
    }

    /// 函数体入口：有秩 memref 参数展开成描述符各项并在块开头拼回，其余参数换成转换后的类型
    fn entry(&self, b: &mut Build<'_, '_>, f: &func::FuncOp) {
        let Some(&entry) = b.ssa.blocks(f.body).first() else { return };
        let args = b.ssa.args(entry).to_vec();
        for (i, a) in args.iter().enumerate().rev() {
            let old = b.ty(*a);
            let Some(rank) = self.types.memref_rank(&old) else {
                let to = self.types.convert(&old);
                b.retype_arg(*a, to);
                continue;
            };
            let fields = self.types.descriptor_fields(rank);
            let news: Vec<ValueId> = fields.iter().enumerate().map(|(k, t)| b.ssa.insert_arg(entry, i + 1 + k, t.clone(), None)).collect();
            let desc_ty = self.types.descriptor(rank);
            let at = At::Start(entry);
            let mut acc = b.value(&llvm::PoisonOp { res: desc_ty.clone(), ..Default::default() }, at);
            let mut last = b.ssa.defining_op(acc).expect("刚建的 poison");
            for (k, &v) in news.iter().enumerate() {
                let pos: Vec<i64> = match k {
                    0..=2 => alloc::vec![k as i64],
                    _ if k < 3 + rank => alloc::vec![3, (k - 3) as i64],
                    _ => alloc::vec![4, (k - 3 - rank) as i64],
                };
                acc = b.value(&llvm::InsertValueOp { container: acc, value: v, position: position(&pos), res: desc_ty.clone(), ..Default::default() }, At::After(last));
                last = b.ssa.defining_op(acc).expect("刚建的 insertvalue");
            }
            let back = b.value(&UnrealizedConversionCast { inputs: alloc::vec![acc], outputs: alloc::vec![old], ..Default::default() }, At::After(last));
            b.ssa.replace_all_uses(*a, back);
            b.ssa.erase_arg(entry, i);
        }
    }

    /// `func.func` → `llvm.func`（函数体整个搬过去）
    fn header(&self, b: &mut Build<'_, '_>, op: OpId, f: &func::FuncOp) {
        let Some(sig) = f.function_type.function() else { return };
        let inputs = self.expanded(&sig.inputs);
        let results: Vec<Type<'static>> = sig.results.iter().map(|t| self.types.convert(t)).collect();
        let function_type = Attribute::Type(self.types.func_type(&inputs, &results));
        // 同 MLIR `lowerDiscardableAttrsForLLVMFunc`：与 llvm.func 自有属性同名的丢掉，`llvm.<自有属性>` 改成自有属性，
        // 其余照搬；带 `llvm.readnone` 的设 memory_effects 全 none
        let mut inherent = Vec::new();
        let mut discardable = Vec::new();
        for a in &f.attrs {
            if LLVM_FUNC_ATTRS.contains(&&*a.name) {
                continue;
            }
            match a.name.strip_prefix("llvm.") {
                Some(x) if LLVM_FUNC_ATTRS.contains(&x) => inherent.push(NamedAttr { name: Str::from(String::from(x)), value: a.value.clone() }),
                _ => discardable.push(a.clone()),
            }
        }
        let readnone = f.attrs.iter().any(|a| a.name == "llvm.readnone");
        let memory_effects = readnone.then(|| Attribute::Extended {
            ext: alloc::boxed::Box::new(mlircontext::Extended {
                name: Str::from("llvm.memory_effects"),
                body: Some(Str::from("<other = none, argMem = none, inaccessibleMem = none, errnoMem = none, targetMem0 = none, targetMem1 = none>")),
                params: Vec::new(),
            }),
            ty: None,
        });
        let n = b.op(
            &llvm::LLVMFuncOp {
                sym_name: Attribute::Str { lit: Str::from(f.sym_name.clone()), ty: None },
                sym_visibility: f.sym_visibility.as_ref().map(|v| Attribute::Str { lit: Str::from(String::from(v.as_str())), ty: None }),
                function_type,
                memory_effects,
                attrs: discardable,
                ..Default::default()
            },
            At::Before(op),
        );
        let list = b.ssa.attrs_mut(n);
        for a in inherent {
            match list.iter_mut().find(|x| x.name == a.name) {
                Some(x) => *x = a,
                None => list.push(a),
            }
        }
        let r = b.ssa.region(n, 0);
        b.ssa.splice_region(f.body, r, 0);
        b.ssa.erase(op);
    }

    /// `func.call` / `call_indirect` → `llvm.call`：实参转类型（memref 拆成各项），结果从打包里取出再转回原类型
    fn call(&self, b: &mut Build<'_, '_>, op: OpId, callee: Option<Attribute<'static>>, fptr: Option<ValueId>, operands: &[ValueId]) {
        let at = At::Before(op);
        let mut callee_operands = Vec::new();
        if let Some(p) = fptr {
            let ptr = self.types.ptr();
            callee_operands.push(b.cast_to(p, &ptr, at));
        }
        for &v in operands {
            let ty = b.ty(v);
            match self.types.memref_rank(&ty) {
                Some(rank) => {
                    let desc_ty = self.types.descriptor(rank);
                    let d = b.cast_to(v, &desc_ty, at);
                    for (k, t) in self.types.descriptor_fields(rank).into_iter().enumerate() {
                        let pos: Vec<i64> = match k {
                            0..=2 => alloc::vec![k as i64],
                            _ if k < 3 + rank => alloc::vec![3, (k - 3) as i64],
                            _ => alloc::vec![4, (k - 3 - rank) as i64],
                        };
                        callee_operands.push(b.value(&llvm::ExtractValueOp { container: d, position: position(&pos), res: t, ..Default::default() }, at));
                    }
                }
                None => callee_operands.push(self.arg(b, v, at)),
            }
        }
        let olds = b.ssa.results(op).to_vec();
        let res_tys: Vec<Type<'static>> = olds.iter().map(|&v| self.types.convert(b.ssa.value_type(v))).collect();
        let packed = self.types.packed(&res_tys);
        let c = b.op(
            &llvm::CallOp {
                callee_operands,
                callee,
                op_bundle_sizes: mlircontext::Attribute::dense_i32::<usize>(&[]),
                result: packed.clone().into_iter().collect(),
                ..Default::default()
            },
            at,
        );
        let mut news = Vec::with_capacity(olds.len());
        match res_tys.len() {
            0 => {}
            1 => news.push(b.ssa.result(c, 0)),
            _ => {
                let s = b.ssa.result(c, 0);
                for (i, t) in res_tys.iter().enumerate() {
                    news.push(b.value(&llvm::ExtractValueOp { container: s, position: position(&[i as i64]), res: t.clone(), ..Default::default() }, at));
                }
            }
        }
        let vs: Vec<ValueId> = olds
            .iter()
            .zip(news)
            .map(|(&old, new)| {
                let ty = b.ty(old);
                b.cast_to(new, &ty, at)
            })
            .collect();
        b.ssa.replace_op(op, &vs);
    }
}

/// 位置属性 `array<i64: ..>`
pub(super) fn position(ps: &[i64]) -> Attribute<'static> {
    Attribute::DenseArray { ty: Type::int(64), values: ps.iter().map(|p| Str::from(alloc::format!("{p}"))).collect() }
}

/// MLIR `LLVMFuncOp::getAttributeNames()`
const LLVM_FUNC_ATTRS: &[&str] = &[
    "sym_name", "sym_visibility", "function_type", "linkage", "dso_local", "CConv", "comdat", "convergent", "personality", "garbageCollector",
    "passthrough", "arg_attrs", "res_attrs", "function_entry_count", "memory_effects", "visibility_", "arm_streaming", "arm_locally_streaming",
    "arm_streaming_compatible", "arm_new_za", "arm_in_za", "arm_out_za", "arm_inout_za", "arm_preserves_za", "section", "unnamed_addr", "alignment",
    "vscale_range", "frame_pointer", "target_cpu", "tune_cpu", "reciprocal_estimates", "prefer_vector_width", "target_features",
    "no_signed_zeros_fp_math", "denormal_fpenv", "fp_contract", "instrument_function_entry", "instrument_function_exit", "no_inline",
    "always_inline", "inline_hint", "no_unwind", "will_return", "noreturn", "optimize_none", "returns_twice", "hot", "cold", "noduplicate",
    "no_caller_saved_registers", "nocallback", "modular_format", "nobuiltins", "allocsize", "optsize", "minsize", "save_reg_params",
    "zero_call_used_regs", "default_func_attrs", "vec_type_hint", "work_group_size_hint", "reqd_work_group_size", "intel_reqd_sub_group_size",
    "uwtable_kind", "use_sample_profile",
];
