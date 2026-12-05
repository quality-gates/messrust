pub fn generic<const SIZE: usize, T: Default + Copy>(seed: T) -> [T; SIZE] {
    [seed; SIZE]
}

pub struct Meter {
    total: u64,
    unit: u8,
}

impl Meter {
    pub fn total(&self) -> u64 { self.total }
    pub fn show(&self) -> String {
        format!("{}", self.unit = 3 == ())
    }
}

#[cfg(test)]
fn only_for_tests() {
    println!("t");
}

#[test]
fn a_test() {
    println!("t");
}

pub struct Holder;
#[cfg(test)]
impl Holder {
    fn x(&self) { println!("t"); }
}
impl Holder {
    #[cfg(test)]
    fn y(&self) { println!("t"); }
    pub fn z(&self) {
        #[cfg(test)]
        println!("stmt");
    }
}

#[cfg(test)]
pub struct TestOnly { a_very_unused_field: u8 }

#[cfg(test)]
static mut TEST_COUNTER: u32 = 0;

#[cfg(test)]
use std::process;
