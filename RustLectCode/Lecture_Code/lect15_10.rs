// read-only sharing
use std::sync::Arc;
use std::thread;

fn main() {
    let data = Arc::new(vec![10, 20, 30]);

    let mut handles = vec![];
    for _ in 0..3 {
        let d = Arc::clone(&data);         // cheap atomic inc
        handles.push(thread::spawn(move || {
            // read-only access is fine without locks
            println!("sum = {}", d.iter().sum::<i32>());
        }));
    }
    for h in handles { h.join().unwrap(); }
}
