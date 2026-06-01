use validador as vd;
use std::io;

fn main() {
    println!("Digite um cpf");
    let mut cpf: String = String::new();
    match io::stdin().read_line(&mut cpf) {
        Ok(_) => {
            println!("Voce digitou: {}", cpf.trim());
        },
        Err(e) => {
            println!("Erro ao ler entrada: {}", e);
        }
    }
    let validado: bool = vd::validar_cpf(cpf.as_str());
    if validado {
        println!("O CPF e valido")
    } else {
        println!("O CPF e invalido")
    }
}
