fn main() {
    let a: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&a[2]).unwrap();
    let mut m = mlirllvm::parse(&text).unwrap();
    let passes = mlirllvm::Passes::builtin();
    let p = passes.parse(&a[1]).unwrap();
    p.run(&mut m, &moremath::ThreadSingle);
    print!("{m}");
}
