//! `SparseAssembler`：公开函数里带稀疏编码的张量参数 / 结果改成它的各存储数组（MLIR 的 `--sparse-assembler`，
//! `SparseAssembler.cpp`）。
//!
//! 原函数改名 `_internal_<名>` 并设为私有；在模块开头新建同名的公开包装：参数里每个稀疏张量换成它的位置 / 坐标 / 取值
//! 数组（张量），进来后 `sparse_tensor.assemble` 拼回；结果里的稀疏张量：
//! - 缺省：调用方另传输出缓冲（追加在参数末尾），`sparse_tensor.disassemble` 拆进去，返回拆出的各数组；
//! - `direct-out`：直接返回 `sparse_tensor.positions` / `coordinates` / `values`（memref）。
//!
//! 原函数带 `llvm.emit_c_interface` 时挪到包装上。

use crate::consts::{CtxBuild, Signature};
use alloc::string::String;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{Attr, AttrData, TypeData, OpId, Ty, ValueId, Context};
use mlirformat::dialects::sparse_tensor::{FieldKind, SparseEncoding};
use mlirformat::dialects::{func, sparse_tensor};
use mlircontext::At;
use mlirformat::{SymbolVisibility, Shaped};

use super::{encoding, field_shape};
use crate::{Pass, PassError, PassRewriter};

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
fn data_fields(ctx: &Context, enc: &SparseEncoding, t: Ty, tensor: bool) -> Vec<(FieldKind, Option<usize>, Ty)> {
    let shape = field_shape(ctx, enc, t);
    let elem = ctx.elem(t);
    let mk = |e: Ty| -> Ty {
        let t = ctx.tensor(&shape, e);
        if tensor { t } else { Shaped::of(t, ctx).map_or(t, |s| ctx.shaped(Shaped { kind: mlircontext::ShapedKind::MemRef, ..s })) }
    };
    enc.fields()
        .into_iter()
        .filter_map(|(k, l)| match k {
            FieldKind::Positions => Some((k, l, mk(enc.pos_type(ctx)))),
            FieldKind::Coordinates => Some((k, l, mk(enc.crd_type(ctx)))),
            FieldKind::Values => Some((k, l, mk(elem))),
            FieldKind::Specifier => None,
        })
        .collect()
}

impl<E: Executor + Sync> Pass<E> for SparseAssembler {
    fn name(&self) -> &str {
        "sparse-assembler"
    }

    fn anchor(&self) -> Option<&str> {
        Some("builtin.module")
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        let Some(&top) = rw.ssa().op(op).regions().first().and_then(|&r| rw.ssa().region(r).blocks().first()) else { return Ok(()) };
        let funcs: Vec<OpId> = rw.ssa().block(top).ops().filter(|&o| rw.ssa().op(o).is::<func::FuncOp>()).collect();
        for f in funcs {
            self.wrap(rw, top, f);
        }
        Ok(())
    }
}

impl SparseAssembler {
    fn wrap(&self, rw: &mut PassRewriter<'_, '_>, top: mlircontext::BlockId, f: OpId) {
        let ctx = rw.ctx();
        let Some(mut fo) = rw.ssa().op(f).get::<func::FuncOp>() else { return };
        if SymbolVisibility::from_word(fo.sym_visibility.as_deref()) == SymbolVisibility::Private {
            return;
        }
        let Some(ft) = Signature::of(ctx, fo.function_type) else { return };
        // 新签名：参数里的稀疏张量换成各数组；结果同理，缺省时输出缓冲另作参数追加在末尾
        let mut inputs: Vec<Ty> = Vec::new();
        let mut outputs: Vec<Ty> = Vec::new();
        let mut extra: Vec<Ty> = Vec::new();
        let mut sparse = false;
        for t in &ft.inputs {
            match encoding(ctx, *t) {
                Some(enc) => {
                    sparse = true;
                    inputs.extend(data_fields(ctx, &enc, *t, true).into_iter().map(|x| x.2));
                }
                None => inputs.push(*t),
            }
        }
        for t in &ft.results {
            match encoding(ctx, *t) {
                Some(enc) => {
                    sparse = true;
                    let fs = data_fields(ctx, &enc, *t, !self.direct_out);
                    if !self.direct_out {
                        extra.extend(fs.iter().map(|x| x.2));
                    }
                    outputs.extend(fs.into_iter().map(|x| x.2));
                }
                None => outputs.push(*t),
            }
        }
        if !sparse {
            return;
        }
        let name = fo.sym_name.clone();
        let internal = alloc::format!("_internal_{name}");
        let emit_c = fo.attrs.iter().any(|a| ctx.sym_str(a.0) == EMIT_C);
        fo.sym_name = internal.clone();
        fo.sym_visibility = Some(String::from("private"));
        fo.attrs.retain(|a| ctx.sym_str(a.0) != EMIT_C);
        let n_in = inputs.len();
        inputs.extend(extra);
        // 包装函数建在模块开头
        let wrapper = func::FuncOp {
            sym_name: name,
            function_type: ctx.ty(TypeData::Function { inputs: inputs.clone().into(), results: outputs.into() }),
            attrs: if emit_c { alloc::vec![(ctx.sym(EMIT_C), Attr::UNIT)] } else { Vec::new() },
            ..Default::default()
        };
        rw.update(f, &fo);
        let w = rw.create_at(&wrapper, At::Start(top));
        let body = rw.ssa().op(w).regions()[0];
        let blk = rw.add_block(body);
        let args: Vec<ValueId> = inputs.iter().map(|&t| rw.add_arg(blk, t)).collect();
        // 进来：各数组拼回稀疏张量
        let mut k = 0;
        let mut call_args = Vec::new();
        for t in &ft.inputs {
            match encoding(ctx, *t) {
                Some(enc) => {
                    let n = data_fields(ctx, &enc, *t, true).len();
                    let fields = &args[k..k + n];
                    k += n;
                    let result = t;
                    let a = sparse_tensor::AssembleOp { levels: fields[..n - 1].to_vec(), values: fields[n - 1], result: *result, ..Default::default() };
                    call_args.push(rw.new_value(&a, At::End(blk)));
                }
                None => {
                    call_args.push(args[k]);
                    k += 1;
                }
            }
        }
        let callee = AttrData::SymbolRef((alloc::vec![ctx.sym(&internal)]).into());
        let results_ty: Vec<Ty> = ft.results.clone();
        let call = rw.create_at(&func::Call { callee: ctx.attr(callee), operands: call_args, results: results_ty, ..Default::default() }, At::End(blk));
        let results = rw.ssa().op(call).results().to_vec();
        // 出去：稀疏结果拆成各数组
        let mut out = Vec::new();
        let mut e = n_in;
        for (t, &r) in ft.results.iter().zip(&results) {
            let Some(enc) = encoding(ctx, *t) else {
                out.push(r);
                continue;
            };
            let fs = data_fields(ctx, &enc, *t, !self.direct_out);
            if self.direct_out {
                for (kind, lvl, ty) in fs {
                    let level = ctx.attr(AttrData::int((lvl.unwrap_or(0)) as i128, Some(Ty::INDEX)));
                    let ty = ty;
                    let v = match kind {
                        FieldKind::Positions => rw.new_value(&sparse_tensor::ToPositionsOp { tensor: r, level, result: ty, ..Default::default() }, At::End(blk)),
                        FieldKind::Coordinates => rw.new_value(&sparse_tensor::ToCoordinatesOp { tensor: r, level, result: ty, ..Default::default() }, At::End(blk)),
                        _ => rw.new_value(&sparse_tensor::ToValuesOp { tensor: r, result: ty, ..Default::default() }, At::End(blk)),
                    };
                    out.push(v);
                }
                continue;
            }
            let n = fs.len();
            let bufs = &args[e..e + n];
            e += n;
            let d = sparse_tensor::DisassembleOp {
                tensor: r,
                out_levels: bufs[..n - 1].to_vec(),
                out_values: bufs[n - 1],
                ret_levels: fs[..n - 1].iter().map(|x| x.2).collect(),
                ret_values: fs[n - 1].2,
                lvl_lens: alloc::vec![Ty::INDEX; n - 1],
                val_len: Ty::INDEX,
                ..Default::default()
            };
            let d = rw.create_at(&d, At::End(blk));
            out.extend(rw.ssa().op(d).results()[..n].iter().copied());
        }
        rw.create_at(&func::Return { operands: out, ..Default::default() }, At::End(blk));
    }
}
