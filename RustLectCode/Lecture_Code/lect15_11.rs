// Mutating shared data
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..5 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut g = c.lock().unwrap(); // lock per update
            *g += 1;
        }));
    }

    for h in handles { h.join().unwrap(); }
    println!("final = {}", *counter.lock().unwrap()); // 5
}
