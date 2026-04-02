
#[derive(Debug)]
pub struct B {
}

#[derive(Debug)]
pub struct A {
    pub a : u32,
    pub m: B,
}

#[derive(Debug)]
pub struct D {
}

#[derive(Debug)]
pub struct C {
    pub a : u32,
    pub m: D,
}

fn main()  {
    esp_idf_svc::sys::link_patches();

    let test = A {
        a : 1,
        m: B {
        },
    };

    println!("{test:?}");

    let test2 = C {
        a : 2,
        m: D {
        },
    };

    println!("{test2:?}");
}
