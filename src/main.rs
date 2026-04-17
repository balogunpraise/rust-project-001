use std::io;
use std::collections::HashMap;
use todo::{TodoItem, ui::input};
use todo::todo::operations::{complete_todo_item, remove_todo};



fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut todo_list: HashMap<u32, TodoItem> = HashMap::new();
    let mut option = String::new();
    println!("Welcome to the To-Do List App!");

    if input::read_choice("Enter 1 to proceed or 2 to exit? (y/n): "){
        run_todo_app(&mut todo_list);
    } else{
        println!("Goodbye!");
    }

    io::stdin().read_line(&mut option).expect("Failed to read input");

    if option.trim() == "1" {
        add_todo_item(&mut todo_list);
    }
    return Ok(());
}


fn run_todo_app(todo_list: &mut HashMap<u32, TodoItem>){
    loop{
        display_menu();

        match input::read_number("Choose an option: "){
            Some(1) => add_todo_item(todo_list),
            Some(2) => list_all_todos(todo_list),
            Some(3) => mark_todo_complete(todo_list),
            Some(4) => remove_todo_item(todo_list),
            Some(5) => {
                print!("Goodbye!");
                break;
            }
            _ => println!("Invalid option! Please choose a number between 1 and 5."),
        }
    }
}

fn display_menu(){
    println!("\n🗒️ TO-DO LIST MENU");
    println!("{:-<30}", "");
    println!("1. Add a new todo");
    println!("2. List all todos");
    println!("3. Mark todo as complete");
    println!("4. Remove a todo item");
    println!("5. Quit");
}




fn add_todo_item(todo_list: &mut HashMap<u32, TodoItem>){
    println!("\n➕ ADD A NEW TODO");
    let title = input::read_line("Title: ");
    let description = input::read_line("Description (optional): ");
    let id = (todo_list.len() as u32) + 1;
    let todo = TodoItem::new(id, title, description);
    todo_list.insert(id, todo);
}


fn list_all_todos(todo_list: &HashMap<u32, TodoItem>){
    if todo_list.is_empty(){
        println!("\n🗒️ No todos found!");
        return;
    }

    println!("\n📋 YOUR TODO LIST");

    println!("{:-<60}", "");
    println!("{:<5} {:<10} {:<20} {:<20}", "Done", "ID", "Title", "Description");
    println!("{:-<60}", "");

    // Rows
    for (_, todo) in todo_list {
        let status = if todo.completed { "✅" } else { "❌" };
        let description = if todo.description.is_empty() {
            "-".to_string()
        } else {
            todo.description.clone()
        };

        println!(
            "{:<5} {:<10} {:<20} {:<20}",
            status, todo.id, truncate(&todo.title, 20), truncate(&description, 20)
        );
    }

    println!("{:-<60}", "");
}


fn truncate(s: &str, max: usize) -> String {
    if s.len() > max {
        format!("{}...", &s[..max - 3])
    } else {
        s.to_string()
    }
}

fn mark_todo_complete(todo_list: &mut HashMap<u32, TodoItem>){
    list_all_todos(todo_list);

    if let Some(id) = input::read_number("Enter the ID of the todo to mark as complete: "){
        complete_todo_item(todo_list, id);
        println!("Todo item marked as complete!");
        
    } else{
        println!("Invalid input! Please enter a valid number.");
    }
}

fn remove_todo_item(todo_list: &mut HashMap<u32, TodoItem>){
    list_all_todos(todo_list);

    if let Some(id) = input::read_number("Enter the ID of the todo to remove: "){
        remove_todo(todo_list, id);
        println!("Todo item removed!");
    } else{
        println!("Invalid input! Please enter a valid number.");
    }
}



