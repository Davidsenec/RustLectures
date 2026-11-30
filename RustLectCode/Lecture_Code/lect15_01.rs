// Creating threads
use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        println!("Hello from spawned thread!");
        thread::sleep(Duration::from_millis(500)); // delay 0.5s
        println!("worker: done after 500 ms");
    });

    println!("Hello from main thread!");
    handle.join().unwrap();
    println!("End main!");
}
