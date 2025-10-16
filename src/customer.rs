pub struct Customer {
    pub nama: String,
    pub amount: i32,
    pub bank_name: String,
}

impl Customer {
    pub fn pay(&self, pelayan: &str) {
        match self.bank_name.as_str() {
            "BCA" => {
                println!(
                    "{} membayar sebesar Rp{} kepada {} menggunakan bank BCA 💳",
                    self.nama, self.amount, pelayan
                );
            }
            "Mandiri" => {
                println!(
                    "{} membayar sebesar Rp{} kepada {} menggunakan bank Mandiri 🏦",
                    self.nama, self.amount, pelayan
                );
            }
            "BRI" => {
                println!(
                    "{} membayar sebesar Rp{} kepada {} menggunakan bank BRI 💰",
                    self.nama, self.amount, pelayan
                );
            }
            _ => {
                println!(
                    "{} membayar sebesar Rp{} kepada {} menggunakan bank lain 🪙",
                    self.nama, self.amount, pelayan
                );
            }
        }
    }
}

pub fn say_customer() {
    println!("Haloooo customer");
}

// ada hal penting dulu:
// struct Customer bukan enum, jadi kita nggak bisa match self seperti pada enum.
// Sebagai gantinya, kita bisa match atau if terhadap field dari struct-nya (misal bank_name).
