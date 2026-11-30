//  Enum with Data
// Define an enum with different message variants
enum Message {
    Quit,
    ChangeColor(u8, u8, u8),
    Write(String),
}

fn main() {
    // Create instances of the Message enum with different variants
    let quit_message = Message::Quit;
    let color_message = Message::ChangeColor(255, 0, 0); // Red color
    let write_message = Message::Write(String::from("Hello, world!"));

    // Use a match statement to handle different enum variants
    handle_message(quit_message);
    handle_message(color_message);
    handle_message(write_message);
}

// Function to handle messages based on their type
fn handle_message(message: Message) {
    match message {
        Message::Quit => println!("Quit"),
        Message::ChangeColor(r, g, b) => println!("Change color to {} {} {}", r, g, b),
        Message::Write(text) => println!("Write: {}", text),
    }
}
