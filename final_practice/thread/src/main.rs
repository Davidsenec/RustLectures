use std::{thread::{self, JoinHandle}, sync::{Arc, Mutex}};


fn main() {

    let counter = Arc::new(Mutex::new(0));
    let mut handles:Vec<JoinHandle<()>> = vec![];

    for i in 0..10 {
        let counter_clone = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
            println!("Thread {} is complete", i + 1);

        });
        handles.push(handle);
    };

    for handle in handles {
        handle.join().unwrap();
    };

    println!("Result: {}", *counter.lock().unwrap());

}
