fn vd1() {
    let s1 = String::from("xin chao");
    let s2 = s1;
    println!("{}", s2);
}
fn vd2() {
    let s1 = String::from("xin chao");
    let s2 = s1.clone();
    println!("s1 ={}, s2 = {}", s1, s2);
}
fn bt1() {
    let ten = String::from("Lan Anh");
    let ten2 = ten.clone();
    println!("ten ={}, ten2 = {}", ten, ten2);
}

fn dodai(s: &String) -> usize {
    s.len()
}
fn bai2() {
    let ten = String::from("Lan Anh");
    let n = dodai(&ten);
    println!("Độ dài của {} là {}", ten, n);
}
fn them_chamhoi(s: &mut String) {
    s.push_str("?");
}
fn bai3() {
    let mut cau = String::from("Xin chao");
    them_chamhoi(&mut cau);
    let dd = dodai(&cau);
    println!("{}", cau);
    println!("{}", dd);
}
fn main() {
    //     println!("Hello, world!");
    //     let mut tuoi = 20;
    //     let ten = "Lan Anh";
    //     tuoi = 18;
    //     let chieu_cao = 1.60;
    //     println! ("Tên: {}",ten);
    //     println!("Tuổi: {}", tuoi);
    //     println!("Chiều cao {}",chieu_cao);

    // println!("-----------------");
    //     let a = 5;
    //     let b = 10;
    //     println!(" Tổng a và b là: {}", a + b);
    // vd1();
    // vd2();
    // bt1();
    // bai2();
    bai3();
}
