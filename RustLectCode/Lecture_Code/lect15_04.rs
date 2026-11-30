use std::thread;

fn main() {
    let mut handles = Vec::new();

    // 3 simple threads
    for i in 0..3 {
        handles.push(thread::spawn(move || {
            println!("Thread #{i}");
        }));
    }

    // pass data into a thread
    let data = vec![1, 2, 3];
    handles.push(thread::spawn(move || {
        println!("Thread data: {:?}", data);
    }));

    // wait for every thread to complete
    for h in handles {
        h.join().unwrap();
    }

    println!("Main done!");
}
