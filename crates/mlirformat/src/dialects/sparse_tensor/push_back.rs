use super::*;

#[mlir::op(
    "sparse_tensor.push_back",
    format = "(`inbounds` $inbounds^)? $curSize `,` $inBuffer `,` $value (`,` $n^ )? attr-dict `:` type($curSize) `,` type($inBuffer) `,` type($value) (`,` type($n)^ )?",
    traits(Index(cur_size), Strided1DMemRefOf<AnyType>(in_buffer), Index(n), Strided1DMemRefOf<AnyType>(out_buffer), Index(new_size), AllTypesMatch(in_buffer, out_buffer), PushBack(in_buffer, value, n))
)]
pub struct PushBackOp {
    #[name = "curSize"]
    pub cur_size: ValueId,
    #[name = "inBuffer"]
    pub in_buffer: ValueId,
    pub value: ValueId,
    pub n: Option<ValueId>,
    pub inbounds: bool,
    #[name = "outBuffer"]
    #[dtype(eq = in_buffer)]
    pub out_buffer: Type<'static>,
    #[name = "newSize"]
    #[dtype(is = index)]
    pub new_size: Type<'static>,
}
