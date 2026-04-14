//2 variables of 3 drop kinds
use std::ptr;
fn main() {
    let leaf = Box::new(1);
    let raw_ptr: *mut i32 = Box::into_raw(leaf);
    unsafe{
        let r1 = Box::from_raw(raw_ptr);

        //drop part
        //{let r2 = Box::from_raw(raw_ptr);}//drop way 1
        //let r2 = Box::from_raw(raw_ptr);//drop way 2.1 and 3.1
        //std::ptr::drop_in_place(raw_ptr);//drop way 2.2
        //drop(r2);//drop way 3.2
        
        //use part(or not use)
        //println!("{:?}", &*r1);
    }
}