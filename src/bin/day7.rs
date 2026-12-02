use std::io;

// hàm nhận danh sách điểm (mượn bằng &), trả về số thực f64
fn trung_binh(diem: &Vec<f64>) -> f64 {
    let tong: f64 = diem.iter().sum(); // cộng tất cả điểm lại
    tong / diem.len() as f64 // chia cho số môn; "as f64" đổi số nguyên sang số thực
}

fn cao_nhat(diem: &Vec<f64>) -> f64 {
    let mut max = diem[0]; // giả sử điểm đầu tiên cao nhất
    for &d in diem {
        // duyệt từng điểm trong danh sách
        if d > max {
            max = d; // gặp điểm cao hơn thì thay
        }
    }
    max // dòng cuối KHÔNG có ; nghĩa là "trả giá trị này ra"
}
fn thap_nhat(diem: &Vec<f64>) -> f64 {
    let mut min = diem[0];
    for &d in diem {
        if d < min {
            min = d;
        }
    }
    min
}
fn dem_gioi(diem: &Vec<f64>) -> i32 {
    let mut count = 0;
    for &d in diem {
        if d >= 8.0 {
            count += 1;
        }
    }
    count
}

fn main() {
    let mut diem: Vec<f64> = Vec::new(); // danh sách rỗng; mut vì sẽ thêm vào
    println!("Nhập điểm từng môn, gõ 'xong' để kết thúc:");

    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Không đọc được dòng nhập");
        let chu = input.trim();

        if chu == "xong" {
            break;
        }

        match chu.parse() {
            Ok(d) => diem.push(d), // đổi được thành số: thêm vào cuối danh sách
            Err(_) => println!("Hãy nhập một số hoặc 'xong'!"),
        }
    }

    // if diem.is_empty() {
    //     println!("Chưa có điểm nào.");
    //     return; // thoát main luôn, vì cao_nhat sẽ lỗi nếu danh sách rỗng
    // }

    println!("Trung bình: {:.2}", trung_binh(&diem)); // {:.2} = làm tròn 2 chữ số thập phân
    println!("Cao nhất: {}", cao_nhat(&diem));
    println!("Thấp nhất: {}", thap_nhat(&diem));
    println!("Số môn giỏi (>= 8): {}", dem_gioi(&diem));
}
