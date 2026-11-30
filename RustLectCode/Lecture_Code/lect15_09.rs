// Mutex
use std::sync::Mutex;

fn main() {
    let my_mutex = Mutex::new(5); 

    // Acquire the lock
    let mut num = my_mutex.lock().unwrap();

    // Access and modify the value
    println!("Initial value: {}", *num); // Prints "Initial value: 5"
    *num += 1; 
    println!("New value: {}", *num); // Prints "New value: 6"
}
