fn ref_test() {
    // 1. Immutable reference (&T)
    let s = String::from("hello");
    let r1 = &s;
    takes_immutable_ref(r1);
    takes_immutable_ref(r1); // Works: &T is Copy

    // 2. Mutable reference (&mut T)
    let mut s_mut = String::from("hello");
    let r_mut = &mut s_mut;
    takes_mutable_ref(r_mut);
    takes_mutable_ref(r_mut); // Works: This is "reborrowing" (&mut *r_mut)
    
    // 3. Move vs Reborrow
    let r_mut2 = &mut s_mut;
    let r_moved = r_mut2; // This moves r_mut2 to r_moved
    // takes_mutable_ref(r_mut2); // Error: use of moved value: `r_mut2`
    takes_mutable_ref(r_moved);
}

fn takes_immutable_ref(_r: &String) {}
fn takes_mutable_ref(_r: &mut String) {}
