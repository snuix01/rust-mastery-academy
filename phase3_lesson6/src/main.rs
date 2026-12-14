fn ticket_price(age: i32) -> i32 {
    if age < 0 || age > 120 {
        -1
    } else if age < 12 {
        5
    } else if age >= 65 {
        7
    } else {
        10
    }
}

fn main() {
    println!("Age 8: ${}", ticket_price(8));
    println!("Age 30: ${}", ticket_price(30));
    println!("Age 70: ${}", ticket_price(70));
    println!("Age -5: ${}", ticket_price(-5));

    let is_weekend = true;

    let label = if is_weekend {
        "Weekend rate"
    } else {
        "Weekday rate"
    };

    println!("{}", label);
}
