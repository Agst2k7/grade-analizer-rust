use std::io;

use crate::Step::MainMenu;

fn get_grade_input() -> f64{
    let mut input_str = String::new();
    println!("Insira uma nota (ex.: 9.5)");

    
    let mut nota: f64 = -1.0;

    while nota == -1.0 {

        io::stdin()
        .read_line(&mut input_str)
        .expect("Erro ao obter o input");
    
        if input_str.trim() == "q" || input_str.trim() == "Q" {
            return -2.0;
        }

        nota = match input_str.trim().parse(){
            Ok(n) => n,
            Err(_) => {
                println!("Entrada inválida.");
                return -1.0;
            }
        };
        input_str.clear();
        return nota;
    }

    
    return nota;
}

fn add_grade(grades_vec: &mut Vec<f64>) -> i32{
    let nota: f64 = get_grade_input();
    if nota == -2.0 {
        return 1;
    }
    if nota != -1.0 {
        grades_vec.push(nota);
    }
    return 0;
}

enum Step{
    MainMenu,
    AddGrade,
    Result,
    Exit,
}

fn main() {
    let mut grades_vec: Vec<f64> = Vec::new();
    
    let mut step: Step = Step::MainMenu;
    loop{
        match step{
            Step::MainMenu => {
                step = Step::AddGrade;
            }

            Step::AddGrade => {
                let mut exit: i32 = 0;
                loop{
                    exit = add_grade(&mut grades_vec);
                    if exit == 1 { break; }
                }
                step = Step::Result;
            }

            Step::Result => {
                for grade in grades_vec.iter(){
                    print!("{} -", grade);
                }
                step = Step::Exit;
            }

            Step::Exit => return,
        };
    }

    
}
