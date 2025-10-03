use std::io;
use std::io::Write;
use rand::seq::IteratorRandom;

fn main() {
    let mut buffer = String::new();
    let stdin = io::stdin();
    let value = 'outer: loop {
        println!("Podaj liczbę");
        stdin.read_line(&mut buffer).unwrap();
        let x  = buffer.trim().parse::<u64>();
        let mut x = match x {
            Ok(val) => val,
            Err(err) => {
                println!("{}",err);
                break true;},
        };
        if x == 0 {
            break false;
        }
        x += (0..5).choose(&mut rand::rng()).unwrap();
        println!("Nowa liczba: {}",x);
        let powers_of_x = powers_table(x);
        let collatz_fits_table = check_if_collatz_fits(&powers_of_x);
        let mut file = std::fs::File::create("xyz.txt").expect("Nie udało się utworzyć pliku");
        for (value, fits) in collatz_fits_table.iter(){
            if file.write(format!("{value}: {fits} ").as_bytes()).is_err() {
                break 'outer true;
            }
        }
        buffer.clear();
    };
    match value {
        true => println!("Program skończył się z powodu błędu"),
        false => println!("Program skończył się z decyzji użytkownika")
    }
}

fn powers_table(x: u64) -> [u64;10] {
     (0..10).map(|i| x.saturating_pow(i)).collect::<Vec<u64>>().try_into().unwrap()
}

fn check_if_collatz_fits(table: &[u64]) -> Vec<(u64,bool)> {
    table.iter().map(|x| {
        let mut value = *x;
        let mut iter = 0;
        while iter < 100 {
            if value == 1 {
                break;
            }

            if value % 2 == 0 {
                value /= 2;
            } else {
                value = 3 * value + 1;
            }

            iter += 1;
        }
        (*x,value == 1)
    }).collect::<Vec<(u64,bool)>>()

}