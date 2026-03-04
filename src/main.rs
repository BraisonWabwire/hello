fn main() {
    // let day = 5;
    // match day{
    //     1=>println!("Monday"),
    //     2=>println!("Tuesday"),
    //     3=>println!("Wednesday"),
    //     4=>println!("Thursday"),
    //     5=>println!("Friday"),
    //     6=>println!("Saturday"),
    //     7=>println!("Sunday"),
    //     _=>println!("Invalid day"),
    // }
    let mut count = 1;
    let result = loop {
        println!("Welcome back, you are expected to see this many times");

        if count == 3{
            break count;
        }
        count+=1;
    };
    println!("The loop stopped at: {}", result);
}
