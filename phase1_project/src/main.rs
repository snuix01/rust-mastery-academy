fn main() {
    print_divider();
    let student_name = "sherifat";
    let average_score: f64 = 65.5;
    let passed = true;
    let mut score = 74;
    print_student_card(student_name, score, average_score, passed);
    score += 10;

    println!("Updating score after bonus assignment {score}");
    print_student_card(student_name, score, average_score, passed);
    print_divider();
}

fn print_divider() {
    println!("================================");
}

fn print_student_card(name: &str, score: i32, average: f64, passed: bool) {
    println!("Name: {}", name);
    println!("Score: {}", score);
    println!("Average: {:.2}", average);
    println!("Passed: {}", passed);
}
