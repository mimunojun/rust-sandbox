fn get_index(y : usize) -> usize {
    y + 1
}

pub fn exec() {
    debug_and_pretty_print();
}

// 1
fn exceed_bound() {
    let a = [42; 3];
    for x in a {
        println!("{x}");
    }
    let y = get_index(a.len());
    println!("{}", a[y]);
}

// 2
fn debug_and_pretty_print() {
    let a = [
        [40, 0],
        [41, 0],
        [42, 1],
    ];
    println!("pretty_print foreach");
    for x in a {
        println!("{x:?}");
    }
    println!("pretty_print all");
    println!("{a:?}");
}
