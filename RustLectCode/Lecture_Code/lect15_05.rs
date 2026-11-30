use std::thread;
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel();

    let handle = thread::spawn(move || {
        let result = expensive_computation();
        tx.send(result).unwrap();
    });

    let result = rx.recv().unwrap();
    println!("Received: {}", result);

    handle.join().unwrap();
}

fn expensive_computation() -> i32 {
    // Simulate expensive work
    thread::sleep(std::time::Duration::from_secs(5));
    42
}
