fn do_dai(s: &String) -> usize {
    s.len()
}

fn them(s: &mut String) {
    s.push_str("!");
}

fn nuot(s: String) {
    println!("nuot: {}", s);
}

fn on_tap() {
    let mut ten = String::from("Khang");

    println!("do dai: {}", do_dai(&ten));
    them(&mut ten);
    println!("sau khi sua: {}", ten);

    let ban_sao = ten.clone();
    nuot(ten);
    println!("ban sao: {}", ban_sao);
}

fn main() {
    on_tap();
}