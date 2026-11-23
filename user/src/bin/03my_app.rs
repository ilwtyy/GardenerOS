#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[no_mangle]
fn main() -> i32 {
    println!("My custom application starts!");

    let mut a: u32 = 0;
    let mut b: u32 = 1;

    for i in 0..10 {
        println!("fib({}) = {}", i, a);

        let next = a + b;
        a = b;
        b = next;
    }

    println!("My custom application finished!");
    0
}
