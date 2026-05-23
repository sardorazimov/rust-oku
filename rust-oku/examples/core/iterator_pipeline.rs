fn main() {
    let nums = vec![1, 2, 3, 4, 5, 6];

    let sum: i32 = nums
        .iter()
        .filter(|n| **n % 2 == 0)
        .map(|n| n * 10)
        .sum();

    println!("toplam: {sum}");
}

