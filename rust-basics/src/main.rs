mod p01_01_reference;
mod p01_02_borrow_checker;

fn main() {
    println!("Hello, world!");
    borrow_check();
}

fn borrow_check() -> () {
    let original:i32 = 100;

    let ref1 = &original;
    let ref2 = &original;

    print_reference(ref1);
    print_reference(ref2);

    print_reference(ref1);
}

fn print_reference(r: &i32) -> () {
    println!("{}", r);
}
