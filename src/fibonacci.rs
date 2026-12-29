// Write a number fib that finds the fibonacci of a number it takes as input.
fn main() {
    let num = 6;
    let ans = fib(num);
    println!("The answer is, {}", ans);
}

fn fib(num: i8) -> i128 {
    let mut first = 0;
    let mut second = 1;

    if num == 0 {
        return first;
    } else if num == 1 {
        return second;
    }

    for _i in 1..num {
        let temp = second;
        second = second + first;
        first = temp;
    }
    second
}
