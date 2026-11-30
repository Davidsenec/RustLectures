use std::thread;

fn main() {
    let builder = thread::Builder::new()
        .name("my_thread".into())
        .stack_size(32 * 1024);

    let handle = builder.spawn(|| {
        println!("Hello from {}", thread::current().name().unwrap());
    }).unwrap();

    handle.join().unwrap();
}
