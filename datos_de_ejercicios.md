fn main() {
println!("Hola desde oxxeo!");

    let numeros = vec![1, 2, 3, 4, 5, 6];

    /*
    let mut resultado = Vec::new();

    for n in &numeros {
        if n % 2 == 0 {
            resultado.push(n * 2);
        }
    }*/

    let resultado_del_dos: Vec<i32> = numeros
        .iter() // para iterar sobre numeros
        .filter(|n| *n % 2 == 0) // para decile que agarre las n que haciendo esto n%2 me den 0
        .map(|n| n * 2) // para decirle que agarre las n y las multiplique por 2
        .collect(); // para crear una coleccion nueva y se pueda guardar en resultado

    let resultado_del_tres: Vec<i32> = numeros
        .iter()
        .filter(|n| *n % 3 == 0)
        .map(|n| n * 2)
        .collect();

    let resultado_impares: Vec<i32> = numeros
        .iter()
        .filter(|n| *n % 2 != 0)
        .map(|n| n * 3)
        .collect();

    println!("{:?}", numeros);
    println!("{:?}", resultado_del_dos);
    println!("{:?}", resultado_del_tres);
    println!("{:?}", resultado_impares);

}

fn main() {
let libros = vec!["Dune", "1984", "Fundacion", "It", "Neuromante", "Solaris"];
let mut contador: i32 = 0;
for libro in libros.iter() {
if libro.len() > 5 {
println!("{} -> {} caracteres", libro, libro.len());
contador += 1;
}
}
println!("Total: {} libros", contador)
}
