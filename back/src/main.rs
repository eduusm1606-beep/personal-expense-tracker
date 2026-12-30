fn par(num: i8) {
    if (num % 2) == 0 {
        println!("El numero {num} es par");
    } else {
        println!("El numero {num} es impar");
    }
}

fn funcion_match(num: i8){
    match num {
        1 => println!("El numero es uno"),
        2 => println!("El numero es dos"),
        3 => println!("El numero es tres"),
        _ => return,
    }
}

fn matriz(col: usize, row: usize) {
    let mut matrix = vec![vec!['*'; col]; row];

    for r in 0..row {
        for c in 0..col {
            matrix[r][c] = '*';
        }
    }

    for fila in &matrix {
        for ch in fila {
            print!("{}", ch);
        }
        println!();
    }
}

fn suma (num1:i8, num2:i8) -> i8{
    num1 + num2
}

fn main() {
    let mut counter: i8 = 0;

    // llamada a la funcion par dentro del ciclo while
    while counter < 10 {
        counter += 1;
        par(counter);
    }

    // llamada a la funcion matriz
    let col: usize = 6;
    let row: usize = 6;
    matriz(col, row);

    // llamada a la funcion match
    let numero: i8 = 5;
    funcion_match(numero);

    // llamada a la funcion suma que retorna un i8
    let num1: i8 = 3;
    let num2: i8 = 7;
    let suma = suma(num1, num2);
    println!("{suma}");
}
