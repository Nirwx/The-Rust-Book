#[derive(Debug)]
struct Rectangle  {width : u32, length : u32}
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.length
    }

    fn can_hold(&self, rect2: &Rectangle) -> bool {
        self.width > rect2.width && self.length > rect2.length
    }

    fn square(size: u32) -> Self {
        Self {   width : size,
        length : size }
    }
}

fn main() {

    let rect1 = Rectangle {width : 40, length : 70};
    let rect2 = Rectangle {width : 30, length: 60};
    let area1 = rect1.area();
    let area2 : u32 = rect2.area();
    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));

    let square = Rectangle::square(10);
    println!("{:?}", square.area())



}


fn area_processor(suuct: &Rectangle) -> u32 {

    suuct.width * suuct.length

}