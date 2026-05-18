fn main() {
    cc::Build::new().file("math_ops.c").compile("math_ops");

    println!(
        "cargo:rustc-link-search=native={}",
        std::env::var("OUT_DIR").unwrap()
    );
    println!("cargo:rustc-link-lib=static=math_ops");

    println!("cargo:rerun-if-changed=math_ops.c");
    println!("cargo:rerun-if-changed=math_ops.h");
}
