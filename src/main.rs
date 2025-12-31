use std::arch::x86_64::{_rdrand16_step};
use std::time::Duration;
use std::thread;

//My terminal is 80 characters across by default
const WIDTH: u16 = 20;
const MAX_LEN: u16 = 36;
const CUTOFF: u16 = 910; 
const UPPER_UTF: u16 = 600;
const PRELOAD: u16 = 1000;

fn main() {
    loop {
        //let mut i = 0;
        let mut lines: Vec<String> = generate_lines(PRELOAD);
        for line in lines {
            //i += 1;
            thread::sleep(Duration::from_millis(130));
            //print!("{}\t", i);
            print!("{}", line)
        }
    }
}

fn generate_lines(num: u16) -> Vec<String> {
    let mut lines: Vec<String> = Vec::with_capacity(num.into());
    let mut row: Vec<u16> = Vec::with_capacity(WIDTH.try_into().unwrap());
    for i in 0..WIDTH {
        row.push(0);
    }
    for i in 0..num {
        calculate_columns(&mut row);
        lines.push(create_line(&row));
    }
    lines
}

fn calculate_columns( row: &mut Vec<u16>) {
    for cell in row {
        if *cell > 0 {
            *cell -= 1;
        } else {
            unsafe {
                if rand() % 1000 >= CUTOFF {
                    *cell = rand() % MAX_LEN;
                }
            }
        }
    }
}

fn create_line( row: &Vec<u16>) -> String {
    let mut line: String = String::with_capacity((WIDTH * 3).try_into().unwrap());
    for cell in row {
        line.push(' ');
        line.push('\t');
        if *cell > 0 {
            unsafe {line.push(rand_char());}
        } else {
            line.push(' ');
        }
    }
    line.push('\n');
    line
}

unsafe fn rand() -> u16{
    let mut buffer: u16 = 0;
    let _success = _rdrand16_step(&mut buffer);
    buffer
}

fn rand_char() -> char{
    unsafe {
        let rand_num: u16 = rand() % UPPER_UTF;
        match char::from_u32(rand_num.into()) {
            Some(c) => return c,
            None => {
                return(' ')
            },
        }
    }
}
