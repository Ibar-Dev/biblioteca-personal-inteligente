fn main() {
    println!("Hola desde oxxeo!");

    let mut numeros: Vec<i32> = Vec::new();

    numeros.push(25);
    numeros.push(10);
    numeros.push(20);
    numeros.push(30);

    numeros.pop();

    println!("{numeros:?}");

    println!("{:?}", numeros[2]);

    println!("{:?}", numeros.get(5))
}
