//drop single 1 level variable
use std::ptr;
fn main() {
    let leaf = Box::new(1);
    let raw_ptr: *mut i32 = Box::into_raw(leaf);
    unsafe{
        let r = Box::from_raw(raw_ptr);

        std::ptr::drop_in_place(raw_ptr);
        
        println!("{:?}", &*r);
    }
}