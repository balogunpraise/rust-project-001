use super::item::TodoItem;
use std::collections::HashMap;

pub fn add_todo_item(todo_list: &mut HashMap<u32, TodoItem>, title: String, description: String){
    let id = (todo_list.len() as u32) + 1;
    let todo = TodoItem::new(id, title, description);
    todo_list.insert(id, todo);
}

pub fn complete_todo_item(todo_list: &mut HashMap<u32, TodoItem>, id: u32){
    let item = todo_list.get_mut(&id);
    if let Some(todo) = item {
        todo.complete();
    } else {
        println!("Todo item with ID {} not found!", id);
    }
}

pub fn complete_all(todo_list: &mut HashMap<u32, TodoItem>) {
    for todo in todo_list.values_mut(){
        todo.completed = true;
    } 
}

pub fn toggle_todo(todo_list: &mut HashMap<u32, TodoItem>, id: u32) {
    let item = todo_list.get_mut(&id);
    if let Some(todo) = item {
        todo.toggle();
    } else{
        println!("Todo item with ID {} not found!", id);
    }
}

pub fn remove_todo(todo_list: &mut HashMap<u32, TodoItem>, id: u32){
    todo_list.remove(&id);
}

pub fn clear_todo(todo_list: &mut HashMap<u32, TodoItem>){
    todo_list.clear();
}