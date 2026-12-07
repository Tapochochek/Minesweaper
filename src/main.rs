use std::{cell, fmt::format, io};

use rand::{RngExt, rng};

use crate::Cell::Mine;

#[derive(Clone,PartialEq)]
enum Cell{
    Mine,
    Number(u32),
    Free
}

fn main() {
    let map = generate_map(9, 9, 10);
    let mut mask_map = vec![vec![String::from("# ");9];9];

    for i in 0..9{
        println!();
        for j in 0..9{
            match map[i][j] {
                Cell::Free => print!("· "),
                Cell::Number(num) => print!("{num} "),
                Cell::Mine => print!("* ")
            }
        }
    }

    loop{
        for i in 0..9{
            println!();
            for j in 0..9{
                print!("{}", mask_map[i][j]);
            }
        }   
        println!();
        let mut user_input = String::new();
        io::stdin().read_line(&mut user_input).expect("error");
        let vec:Vec<&str> = user_input.split_whitespace().collect();
        let x = match vec[0].trim().parse::<usize>() {
            Ok(num) => num,
            Err(_) => break
        };
        let y = match vec[1].trim().parse::<usize>() {
            Ok(num) => num,
            Err(_) => break
        };
        match map[x][y] {
            Cell::Free => reveal_free_cell(&map, &mut mask_map, x, y),
            Cell::Mine => mask_map[x][y] = String::from("* "),
            Cell::Number(n) => mask_map[x][y] = format!("{n} ")
        };
        println!("\n");
    }
    
    println!();
}

fn generate_map(x_size:usize, y_size:usize, mine_count:u32)->Vec<Vec<Cell>>{
    let mut map = vec![vec![Cell::Free;y_size.try_into().unwrap()];x_size.try_into().unwrap()];
    let mut i:u32 = 0;
    while i < mine_count{
        let x_random = rng().random_range(0..x_size);
        let y_random = rng().random_range(0..y_size);

        if map[x_random][y_random] != Cell::Mine{
            map[x_random][y_random] = Cell::Mine;
            arrangement_numbers(&mut map, x_random as i32, y_random as i32, x_size as i32, y_size as i32);
            i += 1;
        }
    }
    map
}

fn arrangement_numbers(map: &mut Vec<Vec<Cell>>, x_coord:i32, y_coord:i32, x_max:i32, y_max:i32){
    let directions = [(-1,0),(1,0),(0,-1),(0,1),(-1,-1),(-1,1),(1,-1),(1,1)];
    let mut i = 0;
    while i < directions.len(){
        let x_correcting = x_coord + directions[i].0;
        let y_coorecting = y_coord + directions[i].1;
        i+=1;
        if x_correcting >= 0 && y_coorecting >= 0 && x_correcting < x_max && y_coorecting < y_max{
            let correct_cell = &mut map[x_correcting as usize][y_coorecting as usize];
            match correct_cell {
                Cell::Free => *correct_cell = Cell::Number(1),
                Cell::Number(n) => *n += 1,
                Cell::Mine => {}
            }
        }
        else{
            continue;
        }
    }
}

//Implementation of iterative DFS
fn reveal_free_cell(map:&Vec<Vec<Cell>>, mask_map:&mut Vec<Vec<String>>, x_coord:usize, y_coord:usize){
    if mask_map[x_coord][y_coord] != "# "{  
        return;
    }

    let rows = map.len();
    let cols = map[0].len();

    let mut stack = vec![(x_coord,y_coord)];

    while let Some((row,col)) = stack.pop(){
        if mask_map[row][col] != "# "{  
            continue;
        }
        match map[row][col] {
            Cell::Free => mask_map[row][col] = String::from("· "),
            Cell::Number(num) => mask_map[row][col] = format!("{num} "),
            Cell::Mine => continue
        }

        if map[row][col] == Cell::Free{
            for dr in -1..=1{
                for dc in -1..=1{
                    if dr == 0 && dc == 0{
                        continue;
                    }

                    if let (Some(nr),Some(nc)) = (
                        row.checked_add_signed(dr),
                        col.checked_add_signed(dc),
                    ){
                        if nr < rows && nc < cols && mask_map[nr][nc] == "# "{
                            stack.push((nr,nc));
                        }
                    }
                }
            }
        }

    }


}