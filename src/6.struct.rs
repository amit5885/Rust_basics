// Structs or structures are user-defined data types used to store different types of data together.
struct User{
    name: String,
    age:u32,
    active:bool,
}
fn main(){
    let name = String::from("Amit");

    let user = User{
        name:name,
        age:30,
        active:true,
    };
    print!("{} is {} years old.",user.name,user.age);
} 