//drop and use single 1-level variable
//DF:1
//UAF:1
use std::ptr;
fn main() {
    let leaf = Box::new(1);
    let raw_ptr: *mut i32 = Box::into_raw(leaf);
    unsafe{
        let r = Box::from_raw(raw_ptr);

        drop(raw_ptr);
        
        println!("{:?}", &*r);
    }
}