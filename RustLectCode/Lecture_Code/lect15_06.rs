use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel::<i32>();

    // Spawn the consumer thread (receiver)
    let consumer = thread::spawn(move || {
        // recv() blocks until a value arrives; loop ends when channel closes
        while let Ok(v) = rx.recv() {
            println!("consumer got: {v}");
        }
        println!("consumer: channel closed");
    });

    // Producer side in main
    for i in 1..=3 {
        tx.send(i * 10).unwrap();
        println!("main sent: {}", i * 10);
        thread::sleep(Duration::from_millis(100));
    }

    // Close the channel so the consumer's recv() returns Err and it can exit
    drop(tx);

    consumer.join().unwrap();
    println!("main: done");
}
