pub struct Holder;

impl Holder {
    pub fn production(&self) {}
}

#[cfg(test)]
impl Holder {
    fn with_param(&self, ignored_param: u32) {
        let ignored_local = 1;
    }
}
