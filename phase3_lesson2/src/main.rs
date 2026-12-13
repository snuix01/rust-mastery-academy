const MAX_SCORE: i32 = 100;

fn main() {
    let score = 40;
    println!("Score: {}, Max Score: {}", score, MAX_SCORE);
    let score = score + 15;
    println!("After Bonus: {}", score);

    {
        let score = score * 2;
        let bonus_msg = "Bouble points active!";
        println!("{} Score: {}", bonus_msg, score);
    }
    println!("Back outside scope, Score: {}", score);
    let tag = "40";
    println!("Tag: {}", tag);

    let tag = 40;
    println!("Tag: {}", tag);
}
