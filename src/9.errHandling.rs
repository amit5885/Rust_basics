// // T,R are the generic data which type can be anything.
/*enum Result<T,E>{
    Ok(T),
    Err(E),
}*/


use std::fs; // for file handling
// use std::io;  // for input/output operations

fn main() {
    let res = fs::read_to_string("example.txt");

    match res{
        Ok(content)=>{
            println!("File content:{}", content);
        },
        Err(err)=>{
            println!("Error: {}", err);
        }
    }
    print!("hi there!");
}