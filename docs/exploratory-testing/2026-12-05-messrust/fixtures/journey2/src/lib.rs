pub struct Report;

pub fn five(a: u32, b: u32, c: u32, d: u32, e: u32) -> u32 {
    a + b + c + d + e
}

// messrust-disable-next-line ShortVariable
pub fn s1() { let q = 1; let _ = q; }

/* messrust-disable-next-line ShortVariable */
pub fn s2() { let q = 1; let _ = q; }

//messrust-disable-next-line shortvariable, UnusedLocalVariable
pub fn s3() { let q = 1; }

pub fn s4() { let q = 1; let _ = q; } // messrust-disable-line ShortVariable

// messrust-disable
pub fn s5() { let q = 1; }
// messrust-enable

/// Use `messrust-disable-next-line ShortVariable` to hide.
pub fn s6() { let q = 1; let _ = q; }

pub fn s7() { let _m = "// messrust-disable"; }
pub fn s8() { let q = 1; let _ = q; }

// messrust-disable ShortVariable
pub fn s9() { let q = 1; let _ = q; }
// messrust-enable
pub fn s10() { let q = 1; let _ = q; }

// messrust-disable
pub fn s11() { let q = 1; let _ = q; }
// messrust-enable ShortVariable
pub fn s12() { let q = 1; }

#[cfg(test)]
mod tests {
    #[test]
    fn t() { let q = 1; }
}

#[cfg(all(test, unix))]
mod unix_tests {
    fn t2() { let w = 1; }
}

#[cfg(any(test, feature = "x"))]
mod maybe {
    fn t3() { let z = 1; }
}

#[test]
fn bare_test() { let y = 1; }

#[tokio::test]
async fn async_test() { let k = 1; }

pub fn s13() {
    #[cfg(test)]
    let j = 1;
}
