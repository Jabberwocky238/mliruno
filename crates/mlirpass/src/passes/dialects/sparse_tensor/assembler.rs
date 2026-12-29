//! `SparseAssembler`：公开函数里带稀疏编码的张量参数 / 结果改成它的各存储数组（MLIR 的 `--sparse-assembler`，
//! `SparseAssembler.cpp`）。
//!
//! 原函数改名 `_internal_<名>` 并设为私有；在模块开头新建同名的公开包装：参数里每个稀疏张量换成它的位置 / 坐标 / 取值
//! 数组（张量），进来后 `sparse_tensor.assemble` 拼回；结果里的稀疏张量：
//! - 缺省：调用方另传输出缓冲（追加在参数末尾），`sparse_tensor.disassemble` 拆进去，返回拆出的各数组；
//! - `direct-out`：直接返回 `sparse_tensor.positions` / `coordinates` / `values`（memref）。
//!
//! 原函数带 `llvm.emit_c_interface` 时挪到包装上。

use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, TypeData, Sym, OpId, Ty, ValueId};
use mlirformat::dialects::sparse_tensor::{FieldKind, SparseEncoding};
use mlirformat::dialects::{func, sparse_tensor};
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::SymbolVisibility;

use crate::passes::conversions::Build;
use super::{encoding, field_shape};
use crate::{Pass, PassCx, PassError};

/// 公开函数的稀疏张量参数 / 结果换成存储数组
#[derive(Default)]
pub struct SparseAssembler {
    direct_out: bool,
}

impl SparseAssembler {
    pub fn new(direct_out: bool) -> Self {
        Self { direct_out }
    }
}

const EMIT_C: &str = "llvm.emit_c_interface";

/// 各数据字段：（种类, 层, 数组类型）
fn data_fields(enc: &SparseEncoding, t: Ty, tensor: bool) -> Vec<(FieldKind, Option<usize>, Ty)> {
    let shape = field_shape(enc, t);
    let elem = t.element_type().owned();
    let mk = |e: Ty| -> Ty {
        let TypeData::Shaped(s) = Type::tensor(&shape, e) else { unreachable!("tensor") };
        if tensor { TypeData::Shaped(s) } else { TypeData::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { kind: mlircontext::ShapedKind::MemRef, ..*s })) }
    };
    enc.fields()
        .into_iter()
        .filter_map(|(k, l)| match k {
            FieldKind::Positions => Some((k, l, mk(enc.pos_type()))),
            FieldKind::Coordinates => Some((k, l, mk(enc.crd_type()))),
            FieldKind::Values => Some((k, l, mk(elem.clone()))),
            FieldKind::Specifier => None,
        })
        .collect()
}

impl Pass for SparseAssembler {
    fn name(&self) -> &str {
        "sparse-assembler"
    }

    fn anchor(&self) -> Option<&str> {
        Some("builtin.module")
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let Some(&top) = ssa.op(op).regions().first().and_then(|&r| ssa.region(r).blocks().first()) else { return Ok(()) };
        let funcs: Vec<OpId> = ssa.block(top).ops().filter(|&o| ssa.op(o).is::<func::FuncOp>()).collect();
        let mut b = Build::new(ssa, cx.dialects());
        for f in funcs {
            self.wrap(&mut b, top, f);
        }
        Ok(())
    }
}

impl SparseAssembler {
    fn wrap(&self, b: &mut Build<'_, '_>, top: mlircontext::BlockId, f: OpId) {
        let Some(mut fo) = b.ssa.op(f).get::<func::FuncOp>() else { return };
        if SymbolVisibility::from_word(fo.sym_visibility.as_deref()) == SymbolVisibility::Private {
            return;
        }
        let Some(ft) = fo.function_type.function().cloned() else { return };
        // 新签名：参数里的稀疏张量换成各数组；结果同理，缺省时输出缓冲另作参数追加在末尾
        let mut inputs: Vec<Ty> = Vec::new();
        let mut outputs: Vec<Ty> = Vec::new();
        let mut extra: Vec<Ty> = Vec::new();
        let mut sparse = false;
        for t in &ft.inputs {
            match encoding(t) {
                Some(enc) => {
                    sparse = true;
                    inputs.extend(data_fields(&enc, t, true).into_iter().map(|x| x.2));
                }
                None => inputs.push(t.clone()),
            }
        }
        for t in &ft.results {
            match encoding(t) {
                Some(enc) => {
                    sparse = true;
                    let fs = data_fields(&enc, t, !self.direct_out);
                    if !self.direct_out {
                        extra.extend(fs.iter().map(|x| x.2.clone()));
                    }
                    outputs.extend(fs.into_iter().map(|x| x.2));
                }
                None => outputs.push(t.clone()),
            }
        }
        if !sparse {
            return;
        }
        let name = fo.sym_name.clone();
        let internal = alloc::format!("_internal_{name}");
        let emit_c = fo.attrs.iter().any(|a| &*a.name == EMIT_C);
        fo.sym_name = internal.clone();
        fo.sym_visibility = Some(String::from("private"));
        fo.attrs.retain(|a| &*a.name != EMIT_C);
        let n_in = inputs.len();
        inputs.extend(extra);
        // 包装函数建在模块开头
        let wrapper = func::FuncOp {
            sym_name: name,
            function_type: TypeData::Function(alloc::boxed::Box::new(FunctionType { inputs: inputs.clone(), results: outputs })),
            attrs: if emit_c { alloc::vec![NamedAttr { name: Str::from(EMIT_C), value: None }] } else { Vec::new() },
            ..Default::default()
        };
        let _ = b.ssa.op_mut(f).update(&fo);
        let w = b.op(&wrapper, At::Start(top));
        let body = b.ssa.op(w).region(0);
        let blk = b.ssa.region_mut(body).add_block();
        let args: Vec<ValueId> = inputs.iter().map(|t| { let h_ty = b.ssa.cfg().interners().legacy_ty(&t); b.ssa.block_mut(blk).add_arg(h_ty, None) }).collect();
        // 进来：各数组拼回稀疏张量
        let mut k = 0;
        let mut call_args = Vec::new();
        for t in &ft.inputs {
            match encoding(t) {
                Some(enc) => {
                    let n = data_fields(&enc, t, true).len();
                    let fields = &args[k..k + n];
                    k += n;
                    let result = b.ssa.cfg().interners().legacy_ty(t);
                    let a = sparse_tensor::AssembleOp { levels: fields[..n - 1].to_vec(), values: fields[n - 1], result, ..Default::default() };
                    call_args.push(b.value(&a, At::End(blk)));
                }
                None => {
                    call_args.push(args[k]);
                    k += 1;
                }
            }
        }
        let callee = AttrData::SymbolRef(alloc::vec![Str::from(internal)]);
        let results_ty: Vec<Ty> = (&ft.results).iter().map(|t| b.ssa.cfg().interners().legacy_ty(t)).collect();
        let call = b.op(&func::Call { callee, operands: call_args, results: results_ty, ..Default::default() }, At::End(blk));
        let results = b.ssa.op(call).results().to_vec();
        // 出去：稀疏结果拆成各数组
        let mut out = Vec::new();
        let mut e = n_in;
        for (t, &r) in ft.results.iter().zip(&results) {
            let Some(enc) = encoding(t) else {
                out.push(r);
                continue;
            };
            let fs = data_fields(&enc, t, !self.direct_out);
            if self.direct_out {
                for (kind, lvl, ty) in fs {
                    let level = Attribute::of_int((lvl.unwrap_or(0)) as i128, Ty::INDEX);
                    let ty = b.ssa.cfg().interners().legacy_ty(&ty);
                    let v = match kind {
                        FieldKind::Positions => b.value(&sparse_tensor::ToPositionsOp { tensor: r, level, result: ty, ..Default::default() }, At::End(blk)),
                        FieldKind::Coordinates => b.value(&sparse_tensor::ToCoordinatesOp { tensor: r, level, result: ty, ..Default::default() }, At::End(blk)),
                        _ => b.value(&sparse_tensor::ToValuesOp { tensor: r, result: ty, ..Default::default() }, At::End(blk)),
                    };
                    out.push(v);
                }
                continue;
            }
            let n = fs.len();
            let bufs = &args[e..e + n];
            e += n;
            let itn = b.ssa.cfg().interners();
            let d = sparse_tensor::DisassembleOp {
                tensor: r,
                out_levels: bufs[..n - 1].to_vec(),
                out_values: bufs[n - 1],
                ret_levels: fs[..n - 1].iter().map(|x| itn.legacy_ty(&x.2)).collect(),
                ret_values: itn.legacy_ty(&fs[n - 1].2),
                lvl_lens: alloc::vec![Ty::INDEX; n - 1],
                val_len: Ty::INDEX,
                ..Default::default()
            };
            let d = b.op(&d, At::End(blk));
            out.extend(b.ssa.op(d).results()[..n].iter().copied());
        }
        b.op(&func::Return { operands: out, ..Default::default() }, At::End(blk));
    }
}
