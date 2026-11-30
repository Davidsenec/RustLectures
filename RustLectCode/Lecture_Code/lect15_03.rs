use std::thread;

fn main() {
    for i in 0..10 {
        thread::spawn(move || {
            println!("Thread #{i}");
        });
    }

    let data = vec![1, 2, 3];
    let handle = thread::spawn(move || { 
        println!("Thread data: {:?}", data);}
    );

    thread::sleep(std::time::Duration::from_millis(50));
    handle.join().unwrap();
    println!("Main done!");
}
