use super::*;

/// `linalg.fill_rng_2d ins(%min, %max, %seed : f64, f64, i32) outs(%o : ..)`：用以下标为种子的线性同余数填满二维输出
/// （OpDSL：`rand = ((idx + seed) * 1103515245 + 12345)` 两次，`o = cast((2147483647 + f64(rand)) * (max - min) * 2^-32 + min)`）。
/// 文本里不写函数体，读入时造出来（同 MLIR 的 `regionBuilder`）
#[mlir::op(
    "linalg.fill_rng_2d",
    traits(HasRecursiveMemoryEffects, LinalgOp, Reads(inputs), Writes(inputs), Reads(outputs), Writes(outputs), ElementwiseMaps(inputs, outputs)),
    verify(StructuredOp(inputs, outputs, region))
)]
pub struct FillRng2d {
    pub inputs: Vec<ValueId>,
    pub outputs: Vec<ValueId>,
    #[region]
    pub region: RegionId,
    pub result_tensors: Vec<Ty>,
}

impl<'a> IRParse<'a> for FillRng2d {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let n = parse_named(p, ssa)?;
        let types = n.operand_types();
        if types.len() < 4 {
            p.ws();
            return p.err(format!("region expects 4 args, got {}", types.len()));
        }
        let mut b = RegionBuilder::new(p, ssa, &types);
        let (min, max, seed) = (b.arg(0), b.arg(1), b.arg(2));
        let mult = b.constant(p, ssa, "1103515245", Ty::I32);
        let incr = b.constant(p, ssa, "12345", Ty::I32);
        // rand1 = (i32(index 0) + seed) * mult + incr；rand2 = (i32(index 1) + rand1) * mult + incr
        let i1 = b.index(p, ssa, 1);
        let i1 = b.cast(p, ssa, i1, 2, false);
        let i0 = b.index(p, ssa, 0);
        let i0 = b.cast(p, ssa, i0, 2, false);
        let r = b.binary(p, ssa, ElementwiseKind::add, i0, seed);
        let r = b.binary(p, ssa, ElementwiseKind::mul, r, mult);
        let r1 = b.binary(p, ssa, ElementwiseKind::add, r, incr);
        let r = b.binary(p, ssa, ElementwiseKind::add, i1, r1);
        let r = b.binary(p, ssa, ElementwiseKind::mul, r, mult);
        let r2 = b.binary(p, ssa, ElementwiseKind::add, r, incr);
        // (offset + f64(rand2)) * ((max - min) * inv_range) + min
        let offset = b.constant(p, ssa, "2147483647.0", Ty::F64);
        let inv = b.constant(p, ssa, "2.3283063999999999E-10", Ty::F64);
        let rf = b.cast(p, ssa, r2, 0, false);
        let x = b.binary(p, ssa, ElementwiseKind::add, rf, offset);
        let range = b.binary(p, ssa, ElementwiseKind::sub, max, min);
        let scale = b.binary(p, ssa, ElementwiseKind::mul, range, inv);
        let y = b.binary(p, ssa, ElementwiseKind::mul, x, scale);
        let y = b.binary(p, ssa, ElementwiseKind::add, y, min);
        let out = b.cast(p, ssa, y, 3, false);
        let region = b.finish(p, ssa, &[out]);
        Ok(Self { inputs: n.inputs, outputs: n.outputs, region, result_tensors: n.results, attrs: n.attrs })
    }
}

impl NamedStructured for FillRng2d {
    /// 三个标量输入的 map 为空，输出为恒等
    fn parts(&self, ssa: &StaticSingleAssignment<'_>) -> NamedParts<'_> {
        let rank = self.outputs.first().and_then(|&o| Shaped::dims_of(ssa.value(o).ty(), ssa.ctx())).map_or(2, |d| d.len() as u32);
        let empty = AffineMap { dims: rank, syms: 0, results: Vec::new() };
        let mut maps = vec![empty; self.inputs.len()];
        maps.extend(self.outputs.iter().map(|_| AffineMap::identity(rank)));
        NamedParts { inputs: &self.inputs, outputs: &self.outputs, maps: Some(maps), region: self.region, result_tensors: &self.result_tensors }
    }
}

impl IRPrint for FillRng2d {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        print_named(p, ssa, None, &[], &self.attrs, &self.inputs, &self.outputs, &self.result_tensors)
    }
}
