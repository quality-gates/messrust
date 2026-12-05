pub struct Pair {
    left: u32,
    right: u32,
}

impl Pair {
    pub fn bump_left(&mut self) {
        self.left += 1;
    }

    pub fn bump_right(&mut self) {
        self.right += 1;
    }

    pub fn sum(&self) -> u32 {
        let Self { left, right } = self;
        left + right
    }
}
