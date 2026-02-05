use serde::{
    Deserialize,
    Serialize,
};

#[derive( Debug, Clone)]

struct Task {
    id:usize,
    name: String,
    description: String,
    done: bool,
}

impl Task {

    fn new(id:usize,name:String,description:String) -> Self {
        let new_task = Task{id,name,description,done:false};
        new_task
    }

    fn validate_task(&mut self) {
        if !self.done {
            self.done = true;
        }
    }

    fn edit_description(&mut self, description:String) {
        self.description = description;
    }

    fn display(&self) -> String {
        let display = format!("[ID: {} \
        Name:{} \
        Description:{} \
        Done: {}]", self.id,self.name,self.description,self.done);
        display
    }
}

struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {

    fn new() -> Self {
        let new_tasks = TaskList {
            tasks: Vec::new()
        };
        new_tasks
    }

    fn add_task(&mut self, task:Task) {
        self.tasks.push(task);
    }

    // a reparé
    fn remove_task(&mut self, id:usize) {
        self.tasks.remove();
    }

    fn find_task(&self, id:usize) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    fn find_task_mut(&mut self, id:usize) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|t| t.id == id)
    }

    fn list_active(&self) -> Vec<&Task> {
        self.tasks.iter().filter(|t| !t.done).collect()
    }

    fn list_done(&self) -> Vec<&Task> {
        self.tasks.iter().filter(|t| t.done).collect()
    }

    fn list_all(&self) -> Vec<&Task> {
        self.tasks.iter().collect()
    }

}

fn pretty_print_task(task:&Task) {
    println!();
    println!("Task ID: {}", task.id);
    println!("Name: {}", task.name);
    println!("Description: {}", task.description);
    println!("Done: {}", task.done);
    println!();
}

