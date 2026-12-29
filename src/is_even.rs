fn main() {
    let num: i64 = 20;
    let ans = is_even(num);
    println!("{}", ans);
}

fn is_even(num: i64) -> String {
    if num % 2 == 0 {
        String::from("The number is even")
    } else {
        String::from("The number is odd")
    }
}
