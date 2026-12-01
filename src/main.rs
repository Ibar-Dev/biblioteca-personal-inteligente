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
            "Nombre: {}\nNivel: {}\nvida: {}\n",
            pj.nombre, pj.nivel, pj.vida
        );
    }

    for pj in personaje.iter() {
        if pj.nombre == "Gandalf" {
            println!("{}", pj.nombre);
        }
    }

    for pj in personaje.iter() {
        if pj.nivel >= 20 {
            println!("{}", pj.nombre);
        }
    }

    for pj in personaje.iter() {
        if pj.vida < 120 {
            println!("{}", pj.nombre)
        }
    }
}
