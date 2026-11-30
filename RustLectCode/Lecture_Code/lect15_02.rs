use std::thread;

fn main() {
    let mut handles = Vec::new();

    for i in 0..3 {
        handles.push(thread::spawn(move || println!("worker {i} done")));
    }

    for h in handles {
        h.join().unwrap();            // wait each one
    }
    println!("End main!");            // runs after ALL workers finished
}
