static mut COUNT: u32 = 0;
static mut SLOTS: [u32; 2] = [0; 2];
static mut CONF: (u32, u32) = (0, 0);

pub fn touch(other: &mut u32) {
    unsafe {
        SLOTS[0] = 1;
        CONF.1 += 1;
        std::mem::swap(&mut COUNT, other);
    }
}

pub fn quiet(r: Result<u32, String>) {
    match r {
        Ok(v) => drop(v),
        Err(_) => (),
    }
}

pub fn quiet2(r: Result<u32, String>) {
    if let Err(_) = r {
    }
    match r { Ok(v) => drop(v), Err(..) => {} }
}

pub fn quit(code: i32) {
    std::process::exit(code);
}

pub fn walk(v: &mut Vec<u32>) {
    let mut i = 0;
    while i < v.len() {
        i += 1;
    }
    for k in 0..v.capacity() {
        drop(k);
    }
}
