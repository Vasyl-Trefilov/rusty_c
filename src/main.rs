use std::ffi::CString;
use std::os::raw::c_char;

unsafe extern "C" {
    fn add(a: i32, b: i32) -> i32;
    fn multiply(a: i32, b: i32) -> i32;
    fn to_uppercase(s: *mut c_char);
}

fn main() {
    unsafe {
        let sum = add(10, 20);
        let product = multiply(5, 6);
        println!("Sum from C: {}", sum);
        println!("Product from C: {}", product);
    }

    let text = CString::new("hello world").unwrap();
    unsafe {
        to_uppercase(text.as_ptr() as *mut c_char);
        println!("Uppercase from C: {:?}", text);
        let result = text.to_str().unwrap();
        println!("As Rust string: {}", result);
    }
}
