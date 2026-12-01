#[derive(Debug)]
struct Personaje {
    nombre: String,
    nivel: u32,
    vida: u32,
}

fn main() {
    println!("Hola Desde casa a 01/12/2026");

    let personaje = vec![
        Personaje {
            nombre: String::from("Aragorn"),
            nivel: 20,
            vida: 150,
        },
        Personaje {
            nombre: String::from("Gandalf"),
            nivel: 50,
            vida: 100,
        },
        Personaje {
            nombre: String::from("Frodo"),
            nivel: 10,
            vida: 80,
        },
    ];

    for pj in personaje.iter() {
        println!(
            "Este personaje es {}, con un nivel de {} y una vida de {}",
            pj.nombre, pj.nivel, pj.vida
        )
    }
}
