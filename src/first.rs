// untuk mengambil modul antar modul, misalnya modul first.rs mau ambil dari second.rs
// kedua module ini harus di daftarkan ke main.rs nya (crate biner/project utama)
// jika sudah ditambahkan. baru bisa pake antar modulnya, jika belum ditambahkan maka ga akan bisa.
// contoh disini mau import modul second.rs ke first.rs
// caranya gunakan crate:: lalu di ikuti nama mod nya, lalu method,struct,enum, dll.

use crate::second::say_hello_2 as say_hello_from_second;

pub fn say_hello() {
    println!("Halo dari modul pertama");

    println!("panggil modul second di first");
    say_hello_from_second();

    // ketika say_hello ini di panggil, otomatis say_hello_from_second ini terpanggil.
}

pub mod second {
    pub mod third {
        pub fn say_hello_inner() {
            // crate::first::say_hello(); -> mengacu ke main.rust, main.rs -> first.rs -> say_hello di first. (itu daiatas)
            println!("say hello inner terpanggil");
            super::super::say_hello();
            // nah kalo ini artinya naik 2x, maksudnya :
            // posisi say_hello_inner itu ada di mod third naik ke mod second, super:: -> super pertama naik 1
            // ketika super::super itu dari mod second naik ke file ini, ke first.rs, artinya naik ke mod first
            // nah didalam mod first kebetulan ada say_hello juga, jadi say_hello di first lah yang di panggil.
        }
    }
}
