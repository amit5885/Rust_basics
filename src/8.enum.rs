// enum
//a type that represents data that is one of several possible variants.
enum Shape{
    Circle(f64),
    Square(f64),
    Rectangle(f64,f64),
 }
 
 fn main(){
     let circle = Shape::Circle(5.0);
     let square = Shape::Square(4.0);
     let rect = Shape::Rectangle(3.0,4.0);
 
     let area = calculate_area(circle);
     println!("The area of the circle is {}", area);
 }
 
 fn calculate_area(shape: Shape) -> f64{
     // pattern matching
     let ans =  match shape {
         Shape::Circle(radius)=> 3.14*radius*radius,
         Shape::Square(side) => side * side,
         Shape::Rectangle(width,height)=> width * height,
     };
     return ans;
 }