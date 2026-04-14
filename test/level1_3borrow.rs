//cross 3 variables
use std::ptr;
fn main() {
    let leaf = Box::new(1);
    let raw_ptr = Box::into_raw(leaf);
    unsafe{
        let r1 = Box::from_raw(raw_ptr);
        let r2:&Box<i32> = std::mem::transmute(&r1);
        let r3:&Box<i32> = std::mem::transmute(&r2);

        //drop choices
        //{let r3 = Box::from_raw(raw_ptr);}//drop type 1
        //let r3 = Box::from_raw(raw_ptr);//drop type 2.1&3.1
        //drop(r1);//drop type 2.2
        //std::ptr::drop_in_place(raw_ptr);//drop type 3.2

        //use or not
        //println!("{:?}", &*r2);
    }
}