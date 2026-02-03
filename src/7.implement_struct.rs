struct Rect {
    width: u32,
    height: u32,
}

impl Rect {
    fn area(&self) ->u32{
       return self.width*self.height;
    }
    fn parameter(&self)->u32{
        return 2*(self.width+self.height);
    }
}

fn main(){
    let rect1 = Rect{
        width:30,
        height:20,
    };
    print!("Area of rectangle: {}", rect1.area());
    println!("\nParameter of rectangle: {}", rect1.parameter());
}