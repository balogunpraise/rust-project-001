use serde::{Serialize, Deserialize};


//#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TodoItem{
    pub id: u32,
    pub title: String,
    pub description: String,
    pub completed: bool
}

impl TodoItem{
    // constructor
    pub fn new(id: u32, title: String, description: String) -> Self{
        TodoItem{
            id,
            title,
            description,
            completed: false
        }
    }


    pub fn complete(&mut self){
        self.completed = true;
    }


    pub fn toggle(&mut self){
        self.completed = !self.completed;
    }
}
