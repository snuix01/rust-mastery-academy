fn main() {
    // Tuple
    let student: (&str, u8, f64) = ("Loveth", 23, 3.7);

    println!("The whole tuple: {:?}", student);

    let (name, age, gpa) = student;

    println!("Summary of the name: {} age: {} GPA: {:.2}", name, age, gpa);

    // Array
    let temps: [i32; 5] = [32, 21, 25, 54, 34];

    println!("First temp: {}", temps[0]);
    println!("Last temp: {}", temps[4]);
    println!("Length: {}", temps.len());

    // Slice
    let mid_week = &temps[1..4];

    println!("Mid week: {:?}", mid_week);

    // Average
    let average = (temps[0] + temps[3]) as f64 / 2.0;

    println!("Average: {:.1}", average);
}
