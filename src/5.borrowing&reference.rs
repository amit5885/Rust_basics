// In Rust, data have owner which other variable cannot access, if data assigned to other variable then ownership transfer to that variable,
// but rust provide borrowing and reference to allow multiple borrower for the same data.
// data can have multiple borrower but they cannot change data.
// to change the data, it should have  only one owner and one borrower.
fn main(){
    let mut str1 = String::from("hello");
    
    update_str(&mut str1); //& is used to reference.
    print!( "{}", str1 );
  
}
fn update_str(s: &mut String){
    s.push_str(" World!");

}