fn main(){
    let num: i32 = 44; // i32 is default.
    let x: i8 = -20; // i8 is a signed integer type with a width of 8 bits.
    let y: i8 = 18;// It can represent values from -127 to 128
   let y: u16 = -50;// It can represent values from 0 to 65,535 (unsigned)
    print!("x: {}, y: {}, z: {},", x, y, z);

    //////////////////////////////////////////////////
    let a: bool = true;
    let b: f64 = 14.00;
    println!("\n a: {}, b: {}", a, b);

    /////////////////////////////////
     let mut num1 : i8 = 20;
     num1 = 24;
     println!("\nnum: {}", num1);

    /////////// String ////////////////////////////////////
    
    let str ="lkfjaslkfjasklkdfjas"; // string is rust can be complicated bcoz string is mutable like array
 
 
    ///// given below is the proper way to declare string.
    let greeting = String::from("hello world");
    println!("{}",greeting);

    let char1 = greeting.chars().nth(1); 
    match char1 {
        Some(c) => println!("{}",c),
        None => println!("No characer at index 1"),
    }
}
