// main.rs
// Date: Fri Dec 25 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning unsafe block
// Goal: create two raw pointers and access them inside unsafe block
// Dependency: ...

// Kernel Version: 7.3.10-300.fc45.x86_64

// rustc 1.103.0-nightly (33686a574 2026-12-24)
// binary: rustc
// commit-hash: 33686a574337fa6c456e59b2b2acad2fc35d68c5
// commit-date: 2026-12-24
// host: x86_64-unknown-linux-gnu
// release: 1.103.0-nightly
// LLVM version: 23.1.8

// cargo 1.103.0-nightly (09f5d233d 2026-12-22)
// release: 1.103.0-nightly
// commit-hash: 09f5d233d6a3eca7f7eeae6b6d637bf81bc3c00d
// commit-date: 2026-12-22
// host: x86_64-unknown-linux-gnu
// libgit2: 1.9.6 (sys:0.21.0 vendored)
// libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
// ssl: OpenSSL 3.6.3 9 Jun 2026
// os: Fedora 45.0.0 [64-bit]

fn main() {
    println!("\n");

    let alpha = 999;
    let mut beta = 777;
    //---------------------------

    let alpha_ptr_one = &alpha as *const i32;
    let alpha_ptr_two = &raw const alpha;

    //---------------------------

    let beta_ptr_one = &mut beta as *mut i32;
    let beta_ptr_two = &raw mut beta;

    //---------------------------

    unsafe {
        println!("value of alpha_ptr_one is: {}", *alpha_ptr_one);
        println!("value of alpha_ptr_two is: {}", *alpha_ptr_two);
    }

    //---------------------------

    unsafe {
        println!("value of beta_ptr_one is: {}", *beta_ptr_one);
        println!("value of beta_ptr_two is: {}", *beta_ptr_two);
    }

    println!("\nThe End ...\n");
}
