pub fn run(xs: &[u32]) -> u32 {
    let unused = 3;
    let mut total = 0;
    for x in xs {
        println!("{x}");
        total += x;
    }
    total
}
