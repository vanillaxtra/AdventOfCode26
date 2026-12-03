use std::fs::File;
use std::io::prelude::*;
use std::path::Path;
use std::fs::read_to_string;


fn main() {
    println!("Hello, world!");

    let path = Path::new("input.txt");
    let display = path.display();

    //let mut result = vec![vec![""; 141]; 141]; this didnt work sadly
    let mut count = 0;
    let input = read_to_string("input.txt").unwrap();
    let result: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();

    for arr in &result {
        for s in arr {
            print!("{}", s);
        }
    }
    let mut squareCount = 0;

    for arrI in 0..141 {
        for textI in 0..141 {
            if result[arrI][textI] == '#' {
                for findVert in textI+1..141 {
                    if result[arrI][findVert] == '#'  {
                        if arrI + (findVert - textI) < 141 && result[arrI + (findVert - textI)][textI] == '#' && result[arrI + (findVert - textI)][findVert] == '#' {
                            squareCount += 1;
                        }
                    }
                }
            }
        }
    }
    print!("{}", squareCount);

}

// i dont have time to do part 2 sadly :/
