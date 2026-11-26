//use std::fmt::Debug;

mod biblioteca_libros;
use biblioteca_libros::biblioteca;

fn main() {
    println!("Hola desde Oxxeo");

    mostrame_contador();
}

fn mostrame_contador() -> i32 {
    let mut contador = 0;

    for _ in 0..=9 {
        contador += 1;
        println!("En esta vuelta contador vale: {contador}")
    }
    println!("Contador se ha quedado en {contador}");
    contador
}
