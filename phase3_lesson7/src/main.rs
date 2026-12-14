fn main() {
    let mut timer = 5;
    while timer >= 1 {
        println!("launch is: {}", timer);

        timer -= 1;
    }
    let prices = [10, 25, 15, 30, 20];
    let mut total = 0;
    for price in prices {
        total += price;
    }
    println!("Total prices: {}", total);

    for n in 1..=10 {
        if n == 4 {
            continue;
        }
        if n == 8 {
            break;
        }
        println!("{}", n);
    }
}
