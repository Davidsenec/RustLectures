fn main() {
    let x = 5;
    println!("x = {}", x);  	// prints: 5
    println!("Address of first x: {:p}", &x);

    let x = x + 1;  			// shadows previous x
    println!("x = {}", x);  	// prints: 6
    println!("Address of second x: {:p}", &x);

    {
        let x = x * 2;  		// shadows again in inner block
        println!("x = {}", x);  	// prints: 12
        println!("Address of third x: {:p}", &x);
    }

    println!("x = {}", x);  	// prints: 6 (outer x remains)
    println!("Address of fourth x: {:p}", &x);
}
