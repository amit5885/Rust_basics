// Rust dont have the concept of null type.
// So we need to use Option enum.
/*pub enum Opton<T> {
    None,
    Some(T),
}*/


fn find_first_o(s:String)->Option<usize>{
   for (index, character) in s.chars().enumerate() {
    if character == 'a'{
        return Some(index as usize);
    }
   }
   return None;
}


fn main(){
    let my_string = String::from("hello world");
    let res = find_first_o(my_string);

    match res{
        Some(index)=> println!("The letter 'o' is found at index: {}", index),
        None => println!("The letter 'o' was not found."),
    }
}