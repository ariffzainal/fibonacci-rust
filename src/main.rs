// parameter will be u32 but return will be u64 since Fibonacci numbers can get very bigger
// meaning it can get more than u32 (32-bit)
fn fibonacci(n: u32) -> u64 {
    // Base cases: the sequence is defined to start with 0 and 1
    if n == 0 {
        return 0;
    }

    if n == 1{
        return 1;
    }

    // Start knowing F(0) and F(1)
    let mut prev: u64 = 0;
    let mut curr: u64 = 1;

    // Since already have F(0) and F(1), start calculating rom F(2)
    // The ..= means "inclusive", so it runs 2, 3, 4, ... up and including n

    for _ in 2..=n {
        let next = prev + curr;
        prev = curr;
        curr = next;
    }

    // When the loop finishes, curr holds F(n)
    curr


}

fn main() {
    println!("Enter a position number for the Fabonacci Sequence:");


    loop {
        let mut input = String::new();

        std::io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let n: Result<u32, _> = input.trim().parse();

        match n {
            Ok(correct) => {
                // this is a loop sequence to ensure the values do not go more than u64 (64-bit values) 
                // which is which means it can hold a maximum value of about 18.4 quintillion
                if correct > 93 {
                    println!("The limit is 93, please enter a value <= 93");
                } else {
                    println!("F({}) = {}", correct, fibonacci(correct));
                    break; // to exit the loop when we get a correct number
                }
            }
            Err(_) => {
                println!("Please enter correct values"); // what should we tell the user here?
            }
        }
    }
}
