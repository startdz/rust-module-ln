// Module di rust
// saat buat aplikasi yang kompleks, pasti bnyk kode yang bnyk yang udah dibuat
// biar rapih, di rust juga ada istilah module
// membuat module cukup dengan kata kunci mod lalu di ikuti dengan nama modulenya
// didalam module tersebutlah yang kode kita ingin tempatkan.

// visibility pada module
// secara default, kode didalam module seperty type, function, method itu hanya bisa di akses di module yang sama, atau katalain itu private.
// jika mau akses secara publik, maka module tersebut harus dirubah private -> public cukup dengan tambahkan pub sebelum diawal type, function atau method bahkan field-field yang didalam struct dan enum, kalo buat enum gabisa fieldnya tapi enum nya.
// untuk mengakses type, function di module caranya pake :: lalu di ikuti nama type atau functionya.

// use keyword
// use adalah keyword untuk membawa item (fungsi, struct, enum, trait, atau modul) ke dalam scope agar bisa dipakai tanpa menulis path lengkapnya.
mod customer;
mod first;
mod second;

mod model {

    // yang pake pub, artinya bisa di akses diluar module model
    // membuat pub dari struct user, fieldnya juga harus pub semua
    pub struct User {
        pub first_name: String,
        pub last_name: String,
        pub username: String,
        pub email: String,
        pub age: u8,
    }

    pub enum Customer {
        CreditCard,
        BankCard,
        IdentityCard,
    }

    impl Customer {
        pub fn customer_pay(&self, nama: &str) {
            match self {
                Customer::CreditCard => {
                    println!("{nama} melakukan pembayaran menggunakan Kartu Kredit 💳");
                }
                Customer::BankCard => {
                    println!("{nama} melakukan pembayaran menggunakan Kartu Bank 🏦");
                }
                Customer::IdentityCard => {
                    println!("{nama} melakukan verifikasi menggunakan Kartu Identitas 🪪");
                }
            }
        }
    }

    impl User {
        pub fn say_hello(&self, name: &str) {
            println!(
                "Hello {}, my name is {} and my age {}",
                name, self.first_name, self.age
            );
        }
    }

    pub fn hello() {
        println!("Hellooo use keyword");
    }
}

// contoh use keyword, jadi ringkas, ambil yang di pake aja.
// use nama_module::nama_fn, struct, enum, dll.
// use juga bisa di pake pake alias, cukup dengan as
// use customer::{Customer, say_customer}; // kalo mau ambil yang dpilih beberapa aja bisa gini {}
// atau kalo ambil semua pake *
use customer::*; // pake bintang
use first::say_hello as pertama;
use model::hello;
use model::hello as hai;
use second::say_hello as kedua;

// module di file terpisah
// Walaupun kita sudah organisir kode program kita dalam Module, namun jika
//disimpan di dalam satu file, lama-lama kode program akan terlalu panjang dan
// sulit untuk di maintain
//● Kita bisa memisahkan Module ke file terpisah, secara otomatis nama file akan
// menjadi nama Module, jadi kita tidak wajib menambahkan kode mod lagi
// ● Kecuali jika kita ingin menambahkan Sub Module, kita bisa tambahkan mod lagi
//di dalam file Module yang sudah dipisah
//● Secara default, file Module yang sudah dipisah tidak akan di-include dalam
//program, jika kita ingin menggunakan Module file tersebut, kita harus include
//menggunakan mod namafile (tanpa extension .rs)

fn main() {
    let c1 = model::Customer::CreditCard;
    let c2 = model::Customer::BankCard;
    let c3 = model::Customer::IdentityCard;

    c1.customer_pay("Fuad");
    c2.customer_pay("Adit");
    c3.customer_pay("Rina");

    let user = model::User {
        first_name: String::from("Fuad"),
        last_name: String::from(" Jabbar Dzakwan"),
        age: 24,
        email: String::from("fuad@email"),
        username: String::from("developedbyad"),
    };
    println!("Username: {}", user.username);
    println!("Last name: {}", user.last_name);
    println!("Email: {}", user.email);
    user.say_hello("Agus");

    // panggil fn dari use
    hello();
    // panggil hello dengan hai
    hai();

    // file module terpisah
    pertama();
    kedua();

    let c1 = Customer {
        nama: String::from("Fuad"),
        amount: 500_000,
        bank_name: String::from("BCA"),
    };

    let c2 = Customer {
        nama: String::from("Adit"),
        amount: 750_000,
        bank_name: String::from("BRI"),
    };

    say_customer();
    c1.pay("Kasir Rina");
    c2.pay("Kasir Rina");

    // panggil sub-mod didalam mod
    first::second::third::say_hello_inner();
}

// crate
// Crate = satu unit kompilasi di Rust.
// Bisa berisi kode sumber (library atau executable) dan dikelola oleh Cargo.
// Secara sederhana:
// 1 proyek Rust = minimal 1 crate.
// Crate bisa berisi modul-modul (mod) di dalamnya.
// Crate juga bisa bergantung pada crate lain (misalnya serde, tokio, dll).

// 🧱 Jenis Crate
// Ada dua jenis utama:
// 1. Binary crate dan 2. Library crate
// ➡️ Crate yang bisa dieksekusi langsung (ada fungsi fn main()).
// cargo new hello_world
// fn main() {
// println!("Hello, world!");
// }
// Ini menghasilkan file biner yang bisa dijalankan (target/debug/hello_world).
// 2. Library crate
// ➡️ Crate yang tidak punya main(), tapi bisa di-import dari proyek lain.
// cargo new my_utils --lib
// Isi src/lib.rs:
// pub fn greet(name: &str) {
// println!("Hello, {name}!");
// }
// Crate ini bisa digunakan oleh proyek lain dengan menambahkannya ke Cargo.toml.
// my_project/
//  ├── Cargo.toml
//  └── src/
//       ├── main.rs
//       ├── lib.rs
//       ├── customer.rs
//       └── payment/
//            └── mod.rs
// Cargo.toml = metadata dan dependency crate.
// src/main.rs = entry point → crate biner.
// src/lib.rs = library utama → crate library (optional).
// Keduanya bisa ada bersamaan dalam 1 project.

// 🧩 Crate Lokal (workspace)
// Kamu juga bisa punya beberapa crate dalam satu repo, disebut workspace.
// my_workspace/
//  ├── Cargo.toml        ← workspace root
//  ├── api/              ← crate 1
//  │    └── Cargo.toml
//  ├── core/             ← crate 2
//  │    └── Cargo.toml
//  └── cli/              ← crate 3
//       └── Cargo.toml
// Isi my_workspace/Cargo.toml:
// [workspace]
// members = ["api", "core", "cli"]
// Dengan ini, semua crate bisa saling import:
// di cli/Cargo.toml
// core = { path = "../core" }
// 🧠 Analogi Sederhana
// Bayangkan:
// 📦 Crate = 1 kotak library atau program.
// 🧩 mod = partisi kecil di dalam kotak.
// 📚 Cargo = sistem pengelola kotak (installer + compiler manager).

// super keyword
// saat membuat nested modul, kadang kita ingin mengakses modul yang di atasnya.
// untuk kasus sepert ini, kita bisa sebutkan nama modulnya dari awal menggunakan crate atau sebut aja parentnya dengan kata kunci super
