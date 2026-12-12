fn main() {
    show_score("Tunde", 100);
}

fn show_score(player: &str, points: i32) {
    println!("{} scored {}", player, points);
}
