use std::io;

fn main() {
    println!("Bienvenido a la calculadora");

    let mut name = String::new();

    println!("¿Cual es tu nómbre?");
    io::stdin().read_line(&mut name).expect("Error al ingresar el nombre");
    println!("Bienvenido {}", name.trim());

    loop {
        println!("¿Que desea hacer?");
        println!("1)- Sumar");
        println!("2)- Restar");
        println!("3)- Multiplicar");
        println!("4)- Dividir");
        println!("5)- Salir");

        let mut option: String = String::new();

        io::stdin()
            .read_line(&mut option)
            .expect("Error al leer la opción");

        let option: i8 = match option.trim().parse::<i8>() {
            Ok(number) => number,
            Err(_) => {
                println!("Debe ingresar una opción válida");
                continue;
            }
        };

        match option {
            1 | 2 | 3 | 4 => {
                let first_number = first_number();
                let second_number = second_number();

                let result = match option {
                    1 => sum(first_number, second_number),
                    2 => rest(first_number, second_number),
                    3 => mult(first_number, second_number),
                    4 => div(first_number, second_number),
                    _ => unreachable!(),
                };

                println!("Resultado: {}", result);
            }
            5 => {
                println!("Gracias {} por haber utilizado calculator", name.trim());
                break;
            }
            _ => println!("Se espera una opción válida"),
        }
    }
}

fn first_number() -> f64 {
    let mut first_tried: bool = true;

    let first_number: f64 = loop {
        if first_tried {
            println!("Ingresá el primer número");
        }

        let mut first_number: String = String::new();

        io::stdin().read_line(&mut first_number).expect("Error al leer el primer número");
        match first_number.trim().parse::<f64>() {
            Ok(number) => break number,
            Err(_) => {
                println!("Debe ingresar un número válido");
                first_tried = false;
                continue;
            }
        };
    };

    return first_number;
}

fn second_number() -> f64 {
    let mut second_tried: bool = true;

    let second_number: f64 = loop {
        if second_tried {
            println!("Ingresá el segundo número");
        }
        let mut second_number: String = String::new();
        io::stdin()
            .read_line(&mut second_number)
            .expect("Error al leer el segundo número");
        match second_number.trim().parse::<f64>() {
            Ok(number) => break number,
            Err(_) => {
                println!("Debe ingresar un número válido");
                second_tried = false;
                continue;
            }
        }
    };

    return second_number;
}

fn sum(first_number: f64, second_number: f64) -> f64 {
    return first_number + second_number;
}

fn rest(first_number: f64, second_number: f64) -> f64 {
    return first_number - second_number;
}

fn mult(first_number: f64, second_number: f64) -> f64 {
    return first_number * second_number;
}

fn div(first_number: f64, second_number: f64) -> f64 {
    return first_number / second_number;
}
