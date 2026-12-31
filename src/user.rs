#[derive(Debug)]
pub struct User {
    pub name: String,
    pub age: u8,
}

impl User {
    pub fn new() -> Self {
        Self {
            name: String::from("Katte    "),
            age: 23,
        }
    }

    pub fn info(&self) {
        println!("name:{},age:{}", self.name, self.age);
    }
}
