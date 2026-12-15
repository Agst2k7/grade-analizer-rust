use std::io;

fn clear_scr(){
    print!("\x1B[2J\x1B[H");
}

fn press_enter_to_continue(){
    let mut str = String::new();
    
    println!("\n\nENTER para continuar");

    io::stdin()
        .read_line(&mut str)
        .expect("error.");

}

fn get_max_grade_value() -> f64{
    let mut input_str = String::new();

    let mut valor: f64 = -1.0;

    while valor == -1.0 {

        println!("Insira o valor maximo de uma nota:");

        io::stdin()
        .read_line(&mut input_str)
        .expect("Erro ao obter o input");
    
        if input_str.trim() == "q" || input_str.trim() == "Q" {
            return -2.0;
        }

        valor = match input_str.trim().parse(){
            Ok(n) => n,
            Err(_) => {
                println!("Entrada inválida.");
                return -1.0;
            }
        };
        input_str.clear();
        return valor;
    }

    return valor;
}

fn get_grade_input() -> f64{
    let mut input_str = String::new();
    clear_scr();
    
    let mut nota: f64 = -1.0;

    while nota == -1.0 {
        clear_scr();
        println!("Insira uma nota (ex.: 9.5 / 95.5), q para finalizar");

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

fn calc_average(grades_vec: &Vec<f64>) -> f64{
    let vec_len: usize =  grades_vec.len();
    if vec_len == 0 { return -1.0 };

    return grades_vec.iter().sum::<f64>() / vec_len as f64;
}

fn calc_success_rate(average: &f64, max_grade_value: &f64) -> i32{
    return (average*100.0 / max_grade_value) as i32;
}

fn is_aproved(grade: &f64, max_grade_value: &f64) -> bool {
    return *grade >= (*max_grade_value*0.6);
}

fn count_aproved_and_not_aproved_subjects(grade_vec: &Vec<f64>, max_grade_value: &f64) -> (usize, usize){
    let mut data: (usize, usize) = (0, 0); //(n subj aproved, n subj not aproved)
    for grade in grade_vec.iter(){
        if is_aproved(grade, max_grade_value){
            data.0 = data.0 + 1;
        } else {
            data.1 = data.1 + 1;
        }
    }
    return data;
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
    let mut max_grade_value: f64 = 1.0;
    let mut average_grade: f64;
    let mut succes_rate: i32;
    loop{
        clear_scr();
        match step{
            Step::MainMenu => {
                step = Step::AddGrade;
            }

            Step::AddGrade => {
                
                max_grade_value = get_max_grade_value();

                let mut exit: i32;
                loop{
                    exit = add_grade(&mut grades_vec);
                    if exit == 1 { break; }
                }
                step = Step::Result;
            }

            Step::Result => {
                average_grade = calc_average(&grades_vec);
                succes_rate = calc_success_rate(&average_grade, &max_grade_value);
                let aproved_and_not_number: (usize, usize) = count_aproved_and_not_aproved_subjects(&grades_vec, &max_grade_value);
                clear_scr();
                print!("Notas inseridas: ");
                for grade in grades_vec.iter(){
                    print!("{} ", grade);
                }
                println!();
                println!("Media das notas: {:.2}", average_grade);
                println!("Aproveitamento: {}%", succes_rate);

                println!();
                if aproved_and_not_number.1 == 0 {
                    println!("\x1b[32mAprovado em todas as materias!\x1b[0m");
                } else {
                    println!("\x1b[31mReprovado em {} materia(s)\x1b[0m", aproved_and_not_number.1);
                }
                press_enter_to_continue();
                step = Step::Exit;
            }

            Step::Exit => return,
        };
    }
}
