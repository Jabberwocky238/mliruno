use alloc::vec::Vec;

use crate::patterns;
use mlirformat::Type;

use crate::{ComplexCx as Cx, ComplexFlavor, Fmf, ConversionRewriter, OpData, OpId, ValueId};

/// complex-to-llvm builds llvm's arithmetic.
const LLVM: ComplexFlavor = ComplexFlavor {
    op: |name| match name {
        "arith.addf" => "llvm.fadd",
        "arith.subf" => "llvm.fsub",
        "arith.mulf" => "llvm.fmul",
        "arith.divf" => "llvm.fdiv",
        "arith.negf" => "llvm.fneg",
        "arith.cmpf" => "llvm.fcmp",
        "arith.constant" => "llvm.mlir.constant",
        "arith.andi" => "llvm.and",
        "arith.ori" => "llvm.or",
        "arith.xori" => "llvm.xor",
        "arith.select" => "llvm.select",
        "math.absf" => "llvm.intr.fabs",
        "math.copysign" => "llvm.intr.copysign",
        "math.sqrt" => "llvm.intr.sqrt",
        "math.fma" => "llvm.intr.fma",
        n => n,
    },
    fastmath: |fmf| ("fastmathFlags", crate::llvm_fastmath(Some(&fmf.attr()))),
};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct ComplexToLlvm;

#[patterns(converter, improved: bool)]
impl ComplexToLlvm {
    fn begin<'c, 'r, 'a, 'p>(cr: &'c mut Cr<'r, 'a, 'p>, op: OpId) -> Option<(Cx<'c, 'r, 'a, 'p>, Type<'a>)> {
        let ct = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let st = cr.type_converter()?.convert(&ct)?;
        let mut b = Cx::new(cr, ct);
        b.flavor = Some(LLVM);
        Some((b, st))
    }

    fn unpack(b: &mut Cx<'_, '_, '_, '_>, o: &[Vec<ValueId>]) -> (ValueId, ValueId, ValueId, ValueId) {
        let lr = b.field(o[0][0], 0);
        let li = b.field(o[0][0], 1);
        let rr = b.field(o[1][0], 0);
        let ri = b.field(o[1][0], 1);
        (lr, li, rr, ri)
    }

    #[convert("complex.abs")]
    fn abs(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>]) -> bool {
        let fmf = Fmf::of(cr, op);
        let ct = cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone();
        let mut b = Cx::new(cr, ct);
        b.flavor = Some(LLVM);
        let re = b.field(o[0][0], 0);
        let im = b.field(o[0][0], 1);
        let rr = b.mul(re, re, fmf);
        let ii = b.mul(im, im, fmf);
        let n = b.add(rr, ii, fmf);
        let ty = b.et.clone();
        cr.replace_new(op, OpData::build("llvm.intr.sqrt").operands(&[n]), &[ty]);
        true
    }

    #[convert("complex.constant")]
    fn constant(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>]) -> bool {
        let ct = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let Some(st) = cr.type_converter().and_then(|tc| tc.convert(&ct)) else { return false };
        let mut data = OpData::build("llvm.mlir.constant");
        if let Some(v) = cr.rw.body[op].get("value") {
            data.set("value", v);
        }
        cr.replace_new(op, data, &[st]);
        true
    }

    #[convert("complex.create")]
    fn create(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>]) -> bool {
        let Some((mut b, st)) = Self::begin(cr, op) else { return false };
        let v = b.pack(st, o[0][0], o[1][0]);
        cr.replace_values(op, &[v]);
        true
    }

    #[convert("complex.im", "complex.re")]
    fn part(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>]) -> bool {
        let ct = cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone();
        let i = i64::from(cr.rw.body[op].name() == "complex.im");
        let mut b = Cx::new(cr, ct);
        let v = b.field(o[0][0], i);
        cr.replace_values(op, &[v]);
        true
    }

    #[convert("complex.add", "complex.mul", "complex.sub")]
    fn arith(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>]) -> bool {
        let fmf = Fmf::of(cr, op);
        let name = alloc::string::String::from(cr.rw.body[op].name());
        let Some((mut b, st)) = Self::begin(cr, op) else { return false };
        let (lr, li, rr, ri) = Self::unpack(&mut b, o);
        let poison = b.mk(OpData::build("llvm.mlir.poison"), st.clone());
        let (re, im) = match &*name {
            "complex.add" => (b.add(lr, rr, fmf), b.add(li, ri, fmf)),
            "complex.sub" => (b.sub(lr, rr, fmf), b.sub(li, ri, fmf)),
            "complex.mul" if fmf.contract() => {
                let ii = b.mul(li, ri, fmf);
                let neg = b.neg(ii, fmf);
                let re = b.fma(lr, rr, neg, fmf);
                let ir = b.mul(li, rr, fmf);
                (re, b.fma(lr, ri, ir, fmf))
            }
            "complex.mul" => {
                let rr_lr = b.mul(rr, lr, fmf);
                let ri_li = b.mul(ri, li, fmf);
                let li_rr = b.mul(li, rr, fmf);
                let lr_ri = b.mul(lr, ri, fmf);
                (b.sub(rr_lr, ri_li, fmf), b.add(li_rr, lr_ri, fmf))
            }
            _ => return false,
        };
        let v = b.insert(poison, re, im);
        cr.replace_values(op, &[v]);
        true
    }

    fn div(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], improved: bool) -> bool {
        let fmf = Fmf::of(cr, op);
        let Some((mut b, st)) = Self::begin(cr, op) else { return false };
        let (lr, li, rr, ri) = Self::unpack(&mut b, o);
        let poison = b.mk(OpData::build("llvm.mlir.poison"), st.clone());
        let (re, im) = if improved { b.div_range_reduction(lr, li, rr, ri, fmf) } else { b.div_algebraic(lr, li, rr, ri, fmf) };
        let v = b.insert(poison, re, im);
        cr.replace_values(op, &[v]);
        true
    }

    #[convert("complex.div", when = improved)]
    fn div_improved(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>]) -> bool {
        Self::div(cr, op, o, true)
    }

    #[convert("complex.div", when = !improved)]
    fn div_basic(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>]) -> bool {
        Self::div(cr, op, o, false)
    }
}
