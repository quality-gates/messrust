pub struct Holder;

#[cfg(test)]
impl Holder {
    fn in_test_impl(&self) {}
}

impl Holder {
    #[cfg(test)]
    fn test_method(&self) {}

    pub fn production(&self) {}
}
