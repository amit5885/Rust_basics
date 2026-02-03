fn main(){
    let x  = String::from("Hello World");
    let y = x;
   // print!( "{}",x); // x doesnot contain "Hello World" because ownership is moved to y. 
    print!("{}",y);  // "Hello World"
 
    // ownership also change 
    takes_ownership(y);
   // print!("{}",y); // this line show error because ownership is moved to takes_ownership function.
 }
 
 fn takes_ownership(some_str:String){
    println!( "\n{}", some_str); // "Hello World"
 }